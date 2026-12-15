use std::{
    collections::HashMap,
    sync::{Arc, Mutex, mpsc},
    time::Duration,
};

use axum::http::header::{
    ACCEPT, ACCEPT_ENCODING, ACCEPT_LANGUAGE, AUTHORIZATION, CACHE_CONTROL, CONNECTION, CONTENT_TYPE, DNT, HOST, ORIGIN, PRAGMA, REFERER,
    SEC_WEBSOCKET_ACCEPT, SEC_WEBSOCKET_EXTENSIONS, SEC_WEBSOCKET_KEY, SEC_WEBSOCKET_PROTOCOL, SEC_WEBSOCKET_VERSION, USER_AGENT,
};
use axum::http::{Method, StatusCode};
use axum::{Router, http::Request, routing::get};
use hyper::header::UPGRADE;
use tokio::{
    sync::{RwLock, mpsc as tokio_mpsc, watch},
    task, time,
};
use tower::ServiceBuilder;
use tower_http::{
    ServiceBuilderExt,
    cors::{Any, CorsLayer},
    timeout::TimeoutLayer,
    trace::TraceLayer,
};

use tracing::Span;

use mongodb::Database;
use tower_http::trace::DefaultMakeSpan;

use crate::{
    api::{chat_controller, games_controller, health_controller, log_controller, reminder_controller, user_controller},
    db::PatDatabase,
    logger,
    models::{chat::packet::WebSocketResponse, user::jwt::get_and_decode_auth_token},
    tasks::{log_creation_task, task_manager::TaskManager},
    util::current_unix_time,
};

const LOGGABLE_METHODS: [Method; 4] = [Method::GET, Method::PUT, Method::POST, Method::DELETE];

pub struct AppState {
    pub db: PatDatabase,
    pub config: Config,
    // RwLock is potentially bad to use here in the scenario where there are many connects and
    // disconnects are being made, maybe 400k users for a 4GHz processor. App state will lock every
    // single time there is a connect/disconnect and prevent processing messages being sent while
    // active_connections is being updated
    pub active_connections: RwLock<HashMap<String, tokio_mpsc::UnboundedSender<WebSocketResponse>>>,
    pub task_manager: Arc<Mutex<TaskManager>>,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub connection_string: String,
    pub jwt_secret: String,
    pub jwt_max_age: i32,
    pub app_secret: String,
}

impl Config {
    pub fn init() -> Self {
        let connection_string = dotenv!("CONNECTION_STRING").to_owned();
        let jwt_secret = dotenv!("JWT_SECRET").to_owned();
        let jwt_max_age = dotenv!("JWT_MAX_AGE").to_owned();
        let app_secret = dotenv!("APP_SECRET").to_owned();
        Self {
            connection_string,
            jwt_secret,
            jwt_max_age: jwt_max_age.parse::<i32>().expect("JWT_MAX_AGE was not an i32"),
            app_secret,
        }
    }
}

pub async fn generate_app(database: Database) -> (Router, Arc<Mutex<TaskManager>>) {
    // Set up app config and the database pool
    let config = Config::init();

    // Copy the app secret and db handle as they are passed to tasks and on_request events
    let app_secret = config.app_secret.clone();
    let handle = PatDatabase::new(database);

    // Define the API routes
    let api_routes = Router::<Arc<AppState>>::new()
        .merge(user_controller::user_routes())
        .merge(log_controller::log_routes())
        .merge(reminder_controller::reminder_routes())
        .merge(games_controller::games_routes())
        .merge(chat_controller::chat_routes())
        .merge(health_controller::health_routes());

    // Create a channel to pass log information to the db write task
    let (log_tx, log_rx) = mpsc::channel();

    // Define the trace layer which handles request/response events
    let trace_layer = TraceLayer::new_for_http()
        //.make_span_with(|request: &Request<_>| {})
        .make_span_with(DefaultMakeSpan::default().include_headers(true))
        .on_request(move |request: &Request<_>, _span: &Span| {
            if LOGGABLE_METHODS.contains(request.method()) {
                // If a request does not have an associated user id, mark it as -1
                let user_id = get_and_decode_auth_token(request.headers(), app_secret.as_str()).unwrap_or("-1".to_string());
                let date_time = current_unix_time();
                let new_task = log_creation_task::LogCreationTask::new(request.method().to_string(), request.uri().to_string(), user_id, date_time);
                // TODO: More comprehensive logging
                // This currently logs directly to the console, but might not in the future.
                // probably should not have two different logs happening here. If logger::log_msg
                // swapped to logging to a file/db it would probably not be ideal to write to the disk
                // in this fashion
                logger::log_msg(&new_task);
                // This currently collects log data into a buffer which writes to the db every 5 seconds
                log_tx.send(new_task).unwrap();
                // The above two are meant to do different things. logger::log() is an internal log which may include
                // anything the server is doing, the log task is meant to save user request data in a way that users can
                // query for. Maybe one of these two should be re-named to explain this separation?
            }
        });
    // .on_response(|_response: &Response, _latency: Duration, _span: &Span| {})
    // .on_body_chunk(|_chunk: &Bytes, _latency: Duration, _span: &Span| {})
    // .on_eos(|_trailers: Option<&HeaderMap>, _stream_duration: Duration, _span: &Span| {})
    // .on_failure(|_error: ServerErrorsFailureClass, _latency: Duration, _span: &Span| {});

    // Set up middleware, currently a timeout and CORS config
    let middleware = ServiceBuilder::new()
        .layer(TimeoutLayer::with_status_code(StatusCode::REQUEST_TIMEOUT, Duration::from_secs(30)))
        // TODO: Getting a cross origin warning on the frontend that allow_headers(Any) will not be supported "soon".
        //       Will need to explicitly list headers that are allowed, like Authorization
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_headers([
                    AUTHORIZATION,
                    ACCEPT,
                    ACCEPT_ENCODING,
                    ACCEPT_LANGUAGE,
                    CACHE_CONTROL,
                    CONNECTION,
                    DNT,
                    HOST,
                    ORIGIN,
                    PRAGMA,
                    REFERER,
                    USER_AGENT,
                    CONTENT_TYPE,
                    UPGRADE,
                    SEC_WEBSOCKET_ACCEPT,
                    SEC_WEBSOCKET_EXTENSIONS,
                    SEC_WEBSOCKET_KEY,
                    SEC_WEBSOCKET_VERSION,
                    SEC_WEBSOCKET_PROTOCOL,
                ])
                .allow_methods(Any),
        )
        //.layer(ValidateRequestHeaderLayer::accept("application/json"))
        .compression();

    // Set up tasks
    let cloned_handle = handle.clone();
    let (log_sender, mut log_receiver) = watch::channel("log trigger channel");
    let (log_response_sender, log_response_receiver) = watch::channel("log response channel");
    #[allow(clippy::let_underscore_future)]
    let _create_request_logs = task::spawn(async move {
        // Log creation task will run every 5 seconds
        let mut interval = time::interval(Duration::from_secs(5));
        interval.tick().await; // The first tick of an interval resolves instantly
        let mut should_respond = false;
        loop {
            // This select! allows the task to be run manually so we don't need to wait in a test
            tokio::select! {
                _ = interval.tick() => {}
                _ = log_receiver.changed() => {
                    // Reset the tick interval as the task was manually called some portion of time
                    // into the wait
                    interval.reset();
                    should_respond = true;
                }
            }
            while let Ok(rec) = log_rx.try_recv() {
                rec.write_log(&cloned_handle).await;
            }

            // TODO: Create some kind of record that this task ran and what work it did? This is
            //       in a "unit of execution" and does not return, so there is nobody to return
            //       this data to.

            // This is kind of hacky?
            // We respond here so a manual caller has something to .await on to know when this task
            // finishes running. This allows the timed task to be run on demand in tests
            if should_respond {
                let _ = log_response_sender.send("Jobs done");
                should_respond = false;
            }
        }
    });

    let task_manager = Arc::new(Mutex::new(TaskManager::new(handle.clone(), log_sender, log_response_receiver)));

    // Create app state and the router
    let state = Arc::new(AppState {
        db: handle,
        config,
        active_connections: RwLock::new(HashMap::new()),
        task_manager: task_manager.clone(),
    });
    (
        Router::<Arc<AppState>>::new()
            .route("/", get(root))
            .nest("/api", api_routes)
            .with_state(state)
            .layer(middleware)
            .layer(trace_layer),
        task_manager,
    )
}

// TODO: Replace root with something
async fn root() -> &'static str {
    "Hello, World!"
}
