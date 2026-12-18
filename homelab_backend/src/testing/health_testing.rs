#[cfg(test)]
mod health_testing {
    use hyper::StatusCode;
    use serde_json::json;

    use crate::testing::{
        TestHelper,
        helpers::user_helpers::{create_user, get_user_me},
    };

    use crate::models::health::{ExerciseAmount, exercise::BodyParts};

    use crate::testing::helpers::health_helpers::*;

    #[tokio::test]
    async fn health_feature_crud() {
        let helper = TestHelper::init().await;

        let new_name = "This is a new name for update data";

        // Create a user
        let username = "foo";
        let password = "foo";
        let token = create_user(&helper, username, password).await.unwrap();
        let user = get_user_me(&helper, token.as_str()).await.unwrap();

        // Create a second user
        let username_two = "bar";
        let password_two = "bar";
        let token_user_two = create_user(&helper, username_two, password_two).await.unwrap();

        // -------------------------------------------------------------------------------------------------
        // Exercise CRUD
        // Create an exercise
        let exercise = create_exercise(&helper, token.as_str(), "backshots", "Backshots", "LowerBack")
            .await
            .unwrap();
        assert_eq!(exercise.slug.as_str(), "backshots");
        assert_eq!(exercise.name.as_str(), "Backshots");
        assert_eq!(exercise.user_id, user.id);
        assert_eq!(exercise.body_part, BodyParts::LowerBack);

        // Try to create an exercise with a body part that does not exist
        match create_exercise(&helper, token.as_str(), "new", "New", "i dont exist").await {
            Ok(_) => panic!("Should not be able to create an exercise with an invalid body part"),
            Err((status_code, _msg)) => assert_eq!(
                status_code,
                StatusCode::UNPROCESSABLE_ENTITY,
                "Trying to create an exercise with an invalid body part should 400"
            ),
        };

        // List exercises, there should be one
        let list_exercises_res = list_exercises(&helper, token.as_str()).await.unwrap();
        assert_eq!(list_exercises_res.len(), 1);
        assert_eq!(list_exercises_res[0].id, exercise.id);

        // List exercises as the second user, there should be none
        let list_exercises_other = list_exercises(&helper, token_user_two.as_str()).await.unwrap();
        assert_eq!(list_exercises_other.len(), 0);

        // Get an exercise by ID
        let get_exercise_me = get_exercise(&helper, token.as_str(), exercise.id.as_str()).await.unwrap();
        assert_eq!(get_exercise_me.id, exercise.id);

        // Get an exercise for another user, which should fail
        match get_exercise(&helper, token_user_two.as_str(), exercise.id.as_str()).await {
            Ok(_) => panic!("Should not be able to get the exercise of a different user"),
            Err((status_code, _msg)) => assert_eq!(
                status_code,
                StatusCode::NOT_FOUND,
                "Trying to get the exercise of a different user should result in a 404"
            ),
        };

        // Update an exercise
        let exercise_update_data = json!({"name": new_name});
        let updated_exercise = update_exercise(&helper, token.as_str(), exercise.id.as_str(), exercise_update_data)
            .await
            .unwrap();
        assert_eq!(updated_exercise.name.as_str(), new_name);

        // Try to delete an exercise a user does not own
        match delete_exercise(&helper, token_user_two.as_str(), exercise.id.as_str()).await {
            Ok(_) => panic!("Should not be able to delete the exercise of a different user"),
            Err((status_code, _msg)) => assert_eq!(
                status_code,
                StatusCode::NOT_FOUND,
                "Trying to delete the exercise of a different user should result in a 404"
            ),
        };

        // Delete an exercise
        delete_exercise(&helper, token.as_str(), exercise.id.as_str()).await.unwrap();

        // Try to get a deleted exercise
        match get_exercise(&helper, token.as_str(), exercise.id.as_str()).await {
            Ok(_) => panic!("Trying to get a deleted exercise should fail"),
            Err((status_code, _msg)) => assert_eq!(status_code, StatusCode::NOT_FOUND, "Trying to get a deleted exercise should 404"),
        };

        // -------------------------------------------------------------------------------------------------
        // ExerciseGroup CRUD

        // Try to create an exercise group using an exercise that does not exist
        let bad_exercises: Vec<ExerciseAmount> = vec![ExerciseAmount {
            exercise_id: exercise.id.clone(),
            sets: 4,
            reps: 10,
        }];
        match create_exercise_group(&helper, &token, "leg_day", "Leg Day", bad_exercises.clone()).await {
            Ok(_) => panic!("Should not be able to create an exercise group with a non-existent exercise"),
            Err((status_code, _msg)) => assert_eq!(
                status_code,
                StatusCode::NOT_FOUND,
                "Trying to create an exercise group with a non-existent exercise should result in a 404"
            ),
        }

        // Create an exercise group
        let exercise_two = create_exercise(&helper, token.as_str(), "deadlift", "Deadlift", "Glutes").await.unwrap();
        let exercise_three = create_exercise(&helper, token.as_str(), "squats", "Squats", "Glutes").await.unwrap();
        let exercises: Vec<ExerciseAmount> = vec![
            ExerciseAmount {
                exercise_id: exercise_three.id.clone(),
                sets: 4,
                reps: 10,
            },
            ExerciseAmount {
                exercise_id: exercise_two.id.clone(),
                sets: 4,
                reps: 7,
            },
        ];
        let exercise_group = create_exercise_group(&helper, &token, "leg_day", "Leg Day", exercises.clone())
            .await
            .unwrap();
        assert_eq!(exercise_group.slug.as_str(), "leg_day");
        assert_eq!(exercise_group.name.as_str(), "Leg Day");
        assert_eq!(exercise_group.user_id, user.id);
        assert_eq!(exercise_group.exercises, exercises);

        // List exercise groups, there should be one
        let list_groups = list_exercise_groups(&helper, token.as_str()).await.unwrap();
        assert_eq!(list_groups.len(), 1);
        assert_eq!(list_groups[0].id, exercise_group.id);

        // List exercises as the second user, there should be none
        let list_groups_other = list_exercise_groups(&helper, token_user_two.as_str()).await.unwrap();
        assert_eq!(list_groups_other.len(), 0);

        // Get an exercise group by ID
        let get_exercise_group_me = get_exercise_group(&helper, token.as_str(), exercise_group.id.as_str()).await.unwrap();
        assert_eq!(get_exercise_group_me.id, exercise_group.id);

        // Get an exercise group for another user, which should fail
        match get_exercise_group(&helper, token_user_two.as_str(), exercise_group.id.as_str()).await {
            Ok(_) => panic!("Should not be able to get the exercise group of a different user"),
            Err((status_code, _msg)) => assert_eq!(
                status_code,
                StatusCode::NOT_FOUND,
                "Trying to get the exercise group of a different user should result in a 404"
            ),
        };

        // Update an exercise group
        let exercise_group_update_data = json!({"name": new_name});
        let updated_exercise_group = update_exercise_group(&helper, token.as_str(), exercise_group.id.as_str(), exercise_group_update_data)
            .await
            .unwrap();
        assert_eq!(updated_exercise_group.name.as_str(), new_name);

        // Try to delete an exercise group a user does not own
        match delete_exercise_group(&helper, token_user_two.as_str(), exercise_group.id.as_str()).await {
            Ok(_) => panic!("Should not be able to delete the exercise group of a different user"),
            Err((status_code, _msg)) => assert_eq!(
                status_code,
                StatusCode::NOT_FOUND,
                "Trying to delete the exercise group of a different user should result in a 404"
            ),
        };

        // Delete an exercise group
        delete_exercise_group(&helper, token.as_str(), exercise_group.id.as_str()).await.unwrap();

        // Try to get a deleted exercise group
        match get_exercise_group(&helper, token.as_str(), exercise_group.id.as_str()).await {
            Ok(_) => panic!("Trying to get a deleted exercise group should fail"),
            Err((status_code, _msg)) => assert_eq!(status_code, StatusCode::NOT_FOUND, "Trying to get a deleted exercise group should 404"),
        };

        // -------------------------------------------------------------------------------------------------
        // Workout CRUD
        // Try to create a workout using an exercise that does not exist
        match create_workout(&helper, &token, bad_exercises, None).await {
            Ok(_) => panic!("Should not be able to create a workout with a non-existent exercise"),
            Err((status_code, _msg)) => assert_eq!(
                status_code,
                StatusCode::NOT_FOUND,
                "Trying to create a workout with a non-existent exercise should result in a 404"
            ),
        }

        // Create a workout
        let workout = create_workout(&helper, &token, exercises.clone(), Some(60)).await.unwrap();
        assert_eq!(workout.user_id, user.id);
        assert_eq!(workout.exercises, exercises);
        assert_eq!(workout.workout_length, Some(60));

        // List workouts, there should be one
        let list_exercises_me = list_workouts(&helper, token.as_str()).await.unwrap();
        assert_eq!(list_exercises_me.len(), 1);
        assert_eq!(list_exercises_me[0].id, workout.id);

        // List workouts as the second user, there should be none
        let list_exercises_other = list_workouts(&helper, token_user_two.as_str()).await.unwrap();
        assert_eq!(list_exercises_other.len(), 0);

        // Get a workout by ID
        let get_workout_me = get_workout(&helper, token.as_str(), workout.id.as_str()).await.unwrap();
        assert_eq!(get_workout_me.id, workout.id);

        // Get a workout for another user, which should fail
        match get_workout(&helper, token_user_two.as_str(), workout.id.as_str()).await {
            Ok(_) => panic!("Should not be able to get a workout of a different user"),
            Err((status_code, _msg)) => assert_eq!(
                status_code,
                StatusCode::NOT_FOUND,
                "Trying to get a workout of a different user should result in a 404"
            ),
        };

        // Update a workout
        let workout_update_data = json!({"workout_length": 5});
        let updated_workout = update_workout(&helper, token.as_str(), workout.id.as_str(), workout_update_data)
            .await
            .unwrap();
        assert_eq!(updated_workout.workout_length, Some(5));

        // Try to delete a workout a user does not own
        match delete_workout(&helper, token_user_two.as_str(), workout.id.as_str()).await {
            Ok(_) => panic!("Should not be able to delete a workout of a different user"),
            Err((status_code, _msg)) => assert_eq!(
                status_code,
                StatusCode::NOT_FOUND,
                "Trying to delete a workout of a different user should result in a 404"
            ),
        };

        // Delete a workout
        delete_workout(&helper, token.as_str(), workout.id.as_str()).await.unwrap();

        // Try to get a deleted workout
        match get_workout(&helper, token.as_str(), workout.id.as_str()).await {
            Ok(_) => panic!("Trying to get a deleted workout should fail"),
            Err((status_code, _msg)) => assert_eq!(status_code, StatusCode::NOT_FOUND, "Trying to get a deleted workout should 404"),
        };
    }
}
