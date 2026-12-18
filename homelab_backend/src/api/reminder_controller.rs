use super::get_user_from_auth_header;
use super::return_data::ReturnData;
use crate::app::AppState;
use axum::{
    Json, Router,
    extract::{Path, State},
    http::header::HeaderMap,
    routing::{delete, get, post, put},
};
use axum_extra::extract::Query as ListQuery;
use serde::Deserialize;
use std::sync::Arc;

use crate::models::reminder::{
    Category, Reminder,
    reminder_db::{
        db_delete_reminder, db_update_reminder, delete_category_by_id, get_categories_for_user, get_reminders_for_user, insert_category,
        insert_reminder,
    },
    validation::{CreateCategorySchema, CreateReminderSchema, UpdateReminderSchema},
};

pub fn reminder_routes() -> Router<Arc<AppState>> {
    Router::<Arc<AppState>>::new()
        // Reminders
        .route("/reminders", post(create_reminder))
        .route("/reminders", get(list_reminders))
        .route("/reminders/{reminder_id}", put(update_reminder))
        .route("/reminders/{reminder_id}", delete(delete_reminder))
        // Categories
        .route("/reminders/category", post(create_category))
        .route("/reminders/category", get(get_categories))
        .route("/reminders/category/{category_id}", delete(delete_category))
}

async fn create_category(
    State(app_state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(category_data): Json<CreateCategorySchema>,
) -> ReturnData<Category> {
    let pool = &app_state.db;
    let user = match get_user_from_auth_header(pool, &headers, &app_state.config.app_secret).await {
        Ok(user) => user,
        Err(e) => return e.into(),
    };
    match insert_category(pool, &category_data, user.get_id()).await {
        Ok(category) => ReturnData::created(category),
        Err(db_err) => db_err.into(),
    }
}

async fn get_categories(State(app_state): State<Arc<AppState>>, headers: HeaderMap) -> ReturnData<Vec<Category>> {
    let pool = &app_state.db;
    let user = match get_user_from_auth_header(pool, &headers, &app_state.config.app_secret).await {
        Ok(user) => user,
        Err(e) => return e.into(),
    };
    match get_categories_for_user(pool, user.get_id()).await {
        Ok(categories) => ReturnData::ok(categories),
        Err(e) => e.into(),
    }
}

async fn delete_category(State(app_state): State<Arc<AppState>>, headers: HeaderMap, Path(category_id): Path<String>) -> ReturnData<()> {
    let pool = &app_state.db;
    let user = match get_user_from_auth_header(pool, &headers, &app_state.config.app_secret).await {
        Ok(user) => user,
        Err(e) => return e.into(),
    };
    match delete_category_by_id(pool, category_id.as_str(), user.get_id()).await {
        Ok(_) => ReturnData::ok(()),
        Err(e) => e.into(),
    }
}

async fn create_reminder(
    State(app_state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(reminder_data): Json<CreateReminderSchema>,
) -> ReturnData<Reminder> {
    let pool = &app_state.db;
    let user = match get_user_from_auth_header(pool, &headers, &app_state.config.app_secret).await {
        Ok(user) => user,
        Err(e) => return e.into(),
    };
    match insert_reminder(pool, &reminder_data, user.get_id()).await {
        Ok(reminder) => ReturnData::created(reminder),
        Err(db_err) => db_err.into(),
    }
}

#[derive(Deserialize, Debug)]
struct ListRemindersQueryParams {
    categories: Option<Vec<String>>,
}

async fn list_reminders(
    State(app_state): State<Arc<AppState>>,
    headers: HeaderMap,
    query_params: ListQuery<ListRemindersQueryParams>,
) -> ReturnData<Vec<Reminder>> {
    // TODO: Pagination
    //       Sort
    let pool = &app_state.db;
    let user = match get_user_from_auth_header(pool, &headers, &app_state.config.app_secret).await {
        Ok(user) => user,
        Err(e) => return e.into(),
    };
    match get_reminders_for_user(pool, user.get_id(), query_params.categories.clone()).await {
        Ok(reminders) => ReturnData::ok(reminders),
        Err(db_err) => db_err.into(),
    }
}

// TODO: Get reminder by id

async fn update_reminder(
    State(app_state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(reminder_id): Path<String>,
    Json(update_data): Json<UpdateReminderSchema>,
) -> ReturnData<Reminder> {
    let pool = &app_state.db;
    let _user = match get_user_from_auth_header(pool, &headers, &app_state.config.app_secret).await {
        Ok(user) => user,
        Err(e) => return e.into(),
    };
    match db_update_reminder(pool, reminder_id.as_str(), update_data).await {
        Ok(reminder) => ReturnData::ok(reminder),
        Err(e) => e.into(),
    }
}

async fn delete_reminder(State(app_state): State<Arc<AppState>>, headers: HeaderMap, Path(reminder_id): Path<String>) -> ReturnData<()> {
    let pool = &app_state.db;
    let user = match get_user_from_auth_header(pool, &headers, &app_state.config.app_secret).await {
        Ok(user) => user,
        Err(e) => return e.into(),
    };
    match db_delete_reminder(pool, reminder_id.as_str(), user.get_id()).await {
        Ok(_) => ReturnData::ok(()),
        Err(db_err) => db_err.into(),
    }
}
