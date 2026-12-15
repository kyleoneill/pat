use super::read_auth_header;
use super::return_data::ReturnData;
use crate::app::AppState;
use crate::models::health::{
    exercise::Exercise,
    exercise_group::ExerciseGroup,
    health_db::{
        db_delete_exercise_by_id, db_delete_exercise_group_by_id, db_delete_workout_by_id, db_get_exercise_by_id, db_get_exercise_group_by_id,
        db_get_workout_by_id, db_insert_exercise, db_insert_exercise_group, db_insert_workout, db_list_exercise_groups, db_list_exercises,
        db_list_workouts,
    },
    validation::{CreateExerciseGroupSchema, CreateExerciseSchema, CreateWorkoutSchema},
    workout::Workout,
};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::header::HeaderMap,
    routing::{delete, get, post},
};
use std::sync::Arc;

pub fn health_routes() -> Router<Arc<AppState>> {
    Router::<Arc<AppState>>::new()
        // Exercise
        .route("/health/exercise", post(create_exercise))
        .route("/health/exercise", get(list_exercises))
        .route("/health/exercise/{exercise_id}", get(get_exercise))
        // TODO .route("/health/exercise/{exercise_id}", put(update_exercise))
        .route("/health/exercise/{exercise_id}", delete(delete_exercise))
        // Exercise Group
        .route("/health/exercise_group", post(create_exercise_group))
        .route("/health/exercise_group", get(list_exercise_groups))
        .route("/health/exercise_group/{exercise_group_id}", get(get_exercise_group))
        // TODO .route("/health/exercise_group/{exercise_group_id}", put(update_exercise_group))
        .route("/health/exercise_group/{exercise_group_id}", delete(delete_exercise_group))
        // Workout
        .route("/health/workout", post(create_workout))
        .route("/health/workout", get(list_workouts))
        .route("/health/workout/{workout_id}", get(get_workout))
        // TODO .route("/health/workout/{workout_id}", put(update_workout))
        .route("/health/workout/{workout_id}", delete(delete_workout))
}

// -------------------------------------------------------------------------------------------------
// Section: Exercise
async fn create_exercise(
    State(app_state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(exercise_data): Json<CreateExerciseSchema>,
) -> ReturnData<Exercise> {
    let (pool, user) = match read_auth_header(&app_state, &headers).await {
        Ok(res) => res,
        Err(e) => return e.into(),
    };
    match db_insert_exercise(pool, &exercise_data, user.get_id()).await {
        Ok(exercise) => ReturnData::created(exercise),
        Err(db_err) => db_err.into(),
    }
}

async fn list_exercises(State(app_state): State<Arc<AppState>>, headers: HeaderMap) -> ReturnData<Vec<Exercise>> {
    let (pool, user) = match read_auth_header(&app_state, &headers).await {
        Ok(res) => res,
        Err(e) => return e.into(),
    };
    match db_list_exercises(pool, user.get_id().as_str()).await {
        Ok(exercises) => ReturnData::ok(exercises),
        Err(db_err) => db_err.into(),
    }
}

async fn get_exercise(State(app_state): State<Arc<AppState>>, headers: HeaderMap, Path(exercise_id): Path<String>) -> ReturnData<Exercise> {
    let (pool, user) = match read_auth_header(&app_state, &headers).await {
        Ok(res) => res,
        Err(e) => return e.into(),
    };
    match db_get_exercise_by_id(pool, user.get_id().as_str(), exercise_id.as_str()).await {
        Ok(exercise) => ReturnData::ok(exercise),
        Err(db_err) => db_err.into(),
    }
}

// async fn update_exercise(
//     State(app_state): State<Arc<AppState>>,
//     headers: HeaderMap,
//     Path(exercise_id): Path<String>,
//     Json(update_data): Json<UpdateExerciseSchema>,
// ) -> ReturnData<Exercise> {
//     let pool = &app_state.db;
//     let user = match get_user_from_auth_header(pool, &headers, &app_state.config.app_secret).await {
//         Ok(user) => user,
//         Err(e) => return e.into(),
//     };
//     let update_doc = todo!();
//     match db_update_exercise_by_id(pool, user.get_id().as_str(), exercise_id.as_str(), update_doc).await {
//         Ok(exercise) => ReturnData::ok(exercise),
//         Err(db_err) => db_err.into(),
//     }
// }

async fn delete_exercise(State(app_state): State<Arc<AppState>>, headers: HeaderMap, Path(exercise_id): Path<String>) -> ReturnData<()> {
    let (pool, user) = match read_auth_header(&app_state, &headers).await {
        Ok(res) => res,
        Err(e) => return e.into(),
    };
    match db_delete_exercise_by_id(pool, user.get_id().as_str(), exercise_id.as_str()).await {
        Ok(res) => ReturnData::ok(res),
        Err(db_err) => db_err.into(),
    }
}

// -------------------------------------------------------------------------------------------------
// Section: Exercise Group
async fn create_exercise_group(
    State(app_state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(exercise_group_data): Json<CreateExerciseGroupSchema>,
) -> ReturnData<ExerciseGroup> {
    let (pool, user) = match read_auth_header(&app_state, &headers).await {
        Ok(res) => res,
        Err(e) => return e.into(),
    };
    match db_insert_exercise_group(pool, &exercise_group_data, user.get_id()).await {
        Ok(exercise_group) => ReturnData::created(exercise_group),
        Err(db_err) => db_err.into(),
    }
}

async fn list_exercise_groups(State(app_state): State<Arc<AppState>>, headers: HeaderMap) -> ReturnData<Vec<ExerciseGroup>> {
    let (pool, user) = match read_auth_header(&app_state, &headers).await {
        Ok(res) => res,
        Err(e) => return e.into(),
    };
    match db_list_exercise_groups(pool, user.get_id().as_str()).await {
        Ok(exercise_groups) => ReturnData::ok(exercise_groups),
        Err(db_err) => db_err.into(),
    }
}

async fn get_exercise_group(
    State(app_state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(exercise_group_id): Path<String>,
) -> ReturnData<ExerciseGroup> {
    let (pool, user) = match read_auth_header(&app_state, &headers).await {
        Ok(res) => res,
        Err(e) => return e.into(),
    };
    match db_get_exercise_group_by_id(pool, user.get_id().as_str(), exercise_group_id.as_str()).await {
        Ok(exercise_group) => ReturnData::ok(exercise_group),
        Err(db_err) => db_err.into(),
    }
}

// async fn update_exercise_group(
//     State(app_state): State<Arc<AppState>>,
//     headers: HeaderMap,
//     Path(exercise_id): Path<String>,
//     Json(update_data): Json<UpdateExerciseSchema>,
// ) -> ReturnData<ExerciseGroup> {
//     let pool = &app_state.db;
//     let user = match get_user_from_auth_header(pool, &headers, &app_state.config.app_secret).await {
//         Ok(user) => user,
//         Err(e) => return e.into(),
//     };
//     let update_doc = todo!();
//     match db_update_exercise_by_id(pool, user.get_id().as_str(), exercise_id.as_str(), update_doc).await {
//         Ok(exercise) => ReturnData::ok(exercise),
//         Err(db_err) => db_err.into(),
//     }
// }

async fn delete_exercise_group(State(app_state): State<Arc<AppState>>, headers: HeaderMap, Path(exercise_group_id): Path<String>) -> ReturnData<()> {
    let (pool, user) = match read_auth_header(&app_state, &headers).await {
        Ok(res) => res,
        Err(e) => return e.into(),
    };
    match db_delete_exercise_group_by_id(pool, user.get_id().as_str(), exercise_group_id.as_str()).await {
        Ok(res) => ReturnData::ok(res),
        Err(db_err) => db_err.into(),
    }
}

// -------------------------------------------------------------------------------------------------
// Section: Workout
async fn create_workout(
    State(app_state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(workout_data): Json<CreateWorkoutSchema>,
) -> ReturnData<Workout> {
    let (pool, user) = match read_auth_header(&app_state, &headers).await {
        Ok(res) => res,
        Err(e) => return e.into(),
    };
    match db_insert_workout(pool, user.get_id(), &workout_data).await {
        Ok(workout) => ReturnData::created(workout),
        Err(db_err) => db_err.into(),
    }
}

async fn list_workouts(State(app_state): State<Arc<AppState>>, headers: HeaderMap) -> ReturnData<Vec<Workout>> {
    let (pool, user) = match read_auth_header(&app_state, &headers).await {
        Ok(res) => res,
        Err(e) => return e.into(),
    };
    match db_list_workouts(pool, user.get_id().as_str()).await {
        Ok(workouts) => ReturnData::ok(workouts),
        Err(db_err) => db_err.into(),
    }
}

async fn get_workout(State(app_state): State<Arc<AppState>>, headers: HeaderMap, Path(workout_id): Path<String>) -> ReturnData<Workout> {
    let (pool, user) = match read_auth_header(&app_state, &headers).await {
        Ok(res) => res,
        Err(e) => return e.into(),
    };
    match db_get_workout_by_id(pool, user.get_id().as_str(), workout_id.as_str()).await {
        Ok(workout) => ReturnData::ok(workout),
        Err(db_err) => db_err.into(),
    }
}

// async fn update_workout(
//     State(app_state): State<Arc<AppState>>,
//     headers: HeaderMap,
//     Path(workout_id): Path<String>,
//     Json(update_data): Json<UpdateExerciseSchema>,
// ) -> ReturnData<Workout> {
//     let pool = &app_state.db;
//     let user = match get_user_from_auth_header(pool, &headers, &app_state.config.app_secret).await {
//         Ok(user) => user,
//         Err(e) => return e.into(),
//     };
//     let update_doc = todo!();
//     match db_update_exercise_by_id(pool, user.get_id().as_str(), exercise_id.as_str(), update_doc).await {
//         Ok(exercise) => ReturnData::ok(exercise),
//         Err(db_err) => db_err.into(),
//     }
// }

async fn delete_workout(State(app_state): State<Arc<AppState>>, headers: HeaderMap, Path(workout_id): Path<String>) -> ReturnData<()> {
    let (pool, user) = match read_auth_header(&app_state, &headers).await {
        Ok(res) => res,
        Err(e) => return e.into(),
    };
    match db_delete_workout_by_id(pool, user.get_id().as_str(), workout_id.as_str()).await {
        Ok(res) => ReturnData::ok(res),
        Err(db_err) => db_err.into(),
    }
}
