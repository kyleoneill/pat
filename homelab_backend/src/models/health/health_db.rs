use mongodb::bson;
use mongodb::bson::{Bson, doc};

use crate::{
    db::{MongoModel, PatDatabase, str_to_object_id},
    error_handler::DbError,
    models::health::{
        ExerciseAmount,
        exercise::{BodyParts, Exercise},
        exercise_group::ExerciseGroup,
        validation,
        workout::Workout,
    },
    util::current_unix_time,
};

impl MongoModel for Exercise {
    fn collection_name() -> &'static str {
        "exercise"
    }
    fn model_name() -> &'static str {
        "Exercise"
    }
    fn get_id(&self) -> &str {
        self.id.as_str()
    }
}

impl From<BodyParts> for Bson {
    fn from(body_parts: BodyParts) -> Self {
        mongodb::bson::to_bson(&body_parts).unwrap_or(Bson::Null)
    }
}

impl MongoModel for ExerciseGroup {
    fn collection_name() -> &'static str {
        "exercise_group"
    }
    fn model_name() -> &'static str {
        "Exercise Group"
    }
    fn get_id(&self) -> &str {
        self.id.as_str()
    }
}

impl From<ExerciseAmount> for Bson {
    fn from(exercise_amount: ExerciseAmount) -> Self {
        mongodb::bson::to_bson(&exercise_amount).unwrap_or(Bson::Null)
    }
}

impl MongoModel for Workout {
    fn collection_name() -> &'static str {
        "workout"
    }
    fn model_name() -> &'static str {
        "Workout"
    }
    fn get_id(&self) -> &str {
        self.id.as_str()
    }
}

// -------------------------------------------------------------------------------------------------
// Section: Exercise
pub async fn db_insert_exercise(db_handle: &PatDatabase, data: &validation::CreateExerciseSchema, user_id: String) -> Result<Exercise, DbError> {
    let doc = doc! {
        "slug": data.slug.clone(),
        "name": data.name.clone(),
        "user_id": user_id,
        "body_part": data.body_part.clone(),
    };
    db_handle.insert_and_retrieve_one(doc).await
}

pub async fn db_get_exercise_by_id(db_handle: &PatDatabase, user_id: &str, id: &str) -> Result<Exercise, DbError> {
    let exercise_id = str_to_object_id(id)?;
    let filter_doc = doc! {
        "_id": Bson::ObjectId(exercise_id),
        "user_id": user_id,
    };
    db_handle.find_one(filter_doc).await
}

pub async fn db_list_exercises(db_handle: &PatDatabase, user_id: &str) -> Result<Vec<Exercise>, DbError> {
    // TODO: Optional filter by `body_part` field using `BodyParts` enum
    let filter_doc = doc! {
        "user_id": user_id,
    };
    db_handle.find(filter_doc).await
}

pub async fn db_update_exercise_by_id(
    db_handle: &PatDatabase,
    user_id: &str,
    id: &str,
    update_data: validation::UpdateExerciseSchema,
) -> Result<Exercise, DbError> {
    let exercise_id = str_to_object_id(id)?;
    let filter_doc = doc! {
        "_id": Bson::ObjectId(exercise_id),
        "user_id": user_id,
    };

    let update_doc = match bson::to_document(&update_data) {
        Ok(res) => res,
        Err(_) => return Err(DbError::UnhandledException("Failed to process update request data".to_string())),
    };

    db_handle.find_and_update_one(filter_doc, update_doc).await
}

pub async fn db_delete_exercise_by_id(db_handle: &PatDatabase, user_id: &str, id: &str) -> Result<(), DbError> {
    let exercise_id = str_to_object_id(id)?;
    let filter_doc = doc! {
        "_id": Bson::ObjectId(exercise_id),
        "user_id": user_id,
    };

    // TODO: Verify that no ExerciseGroups depend on this before allowing deletion

    db_handle.delete_one::<Exercise>(filter_doc).await
}

async fn verify_exercises_exist(db_handle: &PatDatabase, user_id: &str, exercises: &[ExerciseAmount]) -> Result<(), DbError> {
    let exercise_ids: Vec<&str> = exercises.iter().map(|exercise| exercise.exercise_id.as_str()).collect();

    for exercise_id in exercise_ids {
        db_get_exercise_by_id(db_handle, user_id, exercise_id).await?;
    }

    Ok(())
}

// -------------------------------------------------------------------------------------------------
// Section: ExerciseGroup
pub async fn db_insert_exercise_group(
    db_handle: &PatDatabase,
    data: &validation::CreateExerciseGroupSchema,
    user_id: String,
) -> Result<ExerciseGroup, DbError> {
    let exercises = data.exercises.clone();

    verify_exercises_exist(db_handle, user_id.as_str(), &exercises).await?;

    let doc = doc! {
        "user_id": user_id,
        "slug": data.slug.clone(),
        "name": data.name.clone(),
        "exercises": exercises,
    };
    db_handle.insert_and_retrieve_one(doc).await
}

pub async fn db_get_exercise_group_by_id(db_handle: &PatDatabase, user_id: &str, id: &str) -> Result<ExerciseGroup, DbError> {
    let exercise_group_id = str_to_object_id(id)?;
    let filter_doc = doc! {
        "_id": Bson::ObjectId(exercise_group_id),
        "user_id": user_id,
    };
    db_handle.find_one(filter_doc).await
}

pub async fn db_list_exercise_groups(db_handle: &PatDatabase, user_id: &str) -> Result<Vec<ExerciseGroup>, DbError> {
    let filter_doc = doc! {
        "user_id": user_id,
    };
    db_handle.find(filter_doc).await
}

pub async fn db_update_exercise_group_by_id(
    db_handle: &PatDatabase,
    user_id: &str,
    id: &str,
    update_data: validation::UpdateExerciseGroupSchema,
) -> Result<ExerciseGroup, DbError> {
    let exercise_group_id = str_to_object_id(id)?;
    let filter_doc = doc! {
        "_id": Bson::ObjectId(exercise_group_id),
        "user_id": user_id,
    };

    let update_doc = match bson::to_document(&update_data) {
        Ok(res) => res,
        Err(_) => return Err(DbError::UnhandledException("Failed to process update request data".to_string())),
    };

    db_handle.find_and_update_one(filter_doc, update_doc).await
}

pub async fn db_delete_exercise_group_by_id(db_handle: &PatDatabase, user_id: &str, id: &str) -> Result<(), DbError> {
    let exercise_group_id = str_to_object_id(id)?;
    let filter_doc = doc! {
        "_id": Bson::ObjectId(exercise_group_id),
        "user_id": user_id,
    };

    db_handle.delete_one::<ExerciseGroup>(filter_doc).await
}

// -------------------------------------------------------------------------------------------------
// Section: Workout
pub async fn db_insert_workout(db_handle: &PatDatabase, user_id: String, data: &validation::CreateWorkoutSchema) -> Result<Workout, DbError> {
    let exercises = data.exercises.clone();

    verify_exercises_exist(db_handle, user_id.as_str(), &exercises).await?;

    let date_time = current_unix_time();

    let mut doc = doc! {
        "user_id": user_id,
        "exercises": exercises,
        "date_time": date_time,
    };

    if let Some(workout_length) = data.workout_length {
        doc.insert("workout_length", workout_length);
    }

    db_handle.insert_and_retrieve_one(doc).await
}

pub async fn db_get_workout_by_id(db_handle: &PatDatabase, user_id: &str, id: &str) -> Result<Workout, DbError> {
    let workout_id = str_to_object_id(id)?;
    let filter_doc = doc! {
        "_id": Bson::ObjectId(workout_id),
        "user_id": user_id,
    };
    db_handle.find_one(filter_doc).await
}

pub async fn db_list_workouts(db_handle: &PatDatabase, user_id: &str) -> Result<Vec<Workout>, DbError> {
    // TODO: This should take a date-range filter arg
    let filter_doc = doc! {
        "user_id": user_id,
    };
    db_handle.find(filter_doc).await
}

pub async fn db_update_workout_by_id(
    db_handle: &PatDatabase,
    user_id: &str,
    id: &str,
    update_data: validation::UpdateWorkoutSchema,
) -> Result<Workout, DbError> {
    let workout_id = str_to_object_id(id)?;
    let filter_doc = doc! {
        "_id": Bson::ObjectId(workout_id),
        "user_id": user_id,
    };

    let update_doc = match bson::to_document(&update_data) {
        Ok(res) => res,
        Err(_) => return Err(DbError::UnhandledException("Failed to process update request data".to_string())),
    };

    db_handle.find_and_update_one(filter_doc, update_doc).await
}

pub async fn db_delete_workout_by_id(db_handle: &PatDatabase, user_id: &str, id: &str) -> Result<(), DbError> {
    let workout_id = str_to_object_id(id)?;
    let filter_doc = doc! {
        "_id": Bson::ObjectId(workout_id),
        "user_id": user_id,
    };

    db_handle.delete_one::<Workout>(filter_doc).await
}
