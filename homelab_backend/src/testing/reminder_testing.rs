#[cfg(test)]
mod reminder_testing {
    use hyper::StatusCode;
    use serde_json::json;

    use crate::{
        models::reminder::{Priority, Reminder, validation::UpdateReminderSchema},
        testing::{TestHelper, TestUser},
    };

    #[tokio::test]
    async fn reminder_crud() {
        let helper = TestHelper::init().await;

        let user = TestUser::new(&helper, Some("foo"), Some("foo")).await;

        // Create two categories
        let created_category = helper
            .create_category(user.get_token(), "test_category", "test_category")
            .await
            .expect("Failed to create a new category");

        let second_category = helper
            .create_category(user.get_token(), "second_category", "second_category")
            .await
            .expect("Failed to create a second new category");

        // Try to create a reminder that points to a category that does not exist
        // TODO: Implement this check

        // Create a reminder which has two associated categories
        let reminder_name = "test_reminder";
        let reminder_categories = vec![created_category.id.clone(), second_category.id.clone()];
        let created_reminder = helper
            .create_reminder(
                user.get_token(),
                reminder_name,
                "test_reminder",
                reminder_categories.clone(),
                Priority::Medium,
            )
            .await
            .expect("Failed to create a new reminder");
        assert_eq!(created_reminder.name.as_str(), reminder_name);
        assert_eq!(created_reminder.description.as_str(), "test_reminder");
        assert_eq!(created_reminder.categories, reminder_categories.clone());
        assert_eq!(created_reminder.priority, Priority::Medium);
        assert_eq!(created_reminder.user_id, user.user_id);

        // Try to delete a category used by a reminder
        match helper.delete_category_by_id(user.get_token(), created_category.id.clone()).await {
            Ok(_) => panic!("Should not be able to delete a category linked to a reminder"),
            Err((status_code, _msg)) => assert_eq!(
                status_code,
                StatusCode::BAD_REQUEST,
                "Trying to delete a category being used by a reminder should fail with a 400"
            ),
        };

        // Create a second reminder which only uses the first category
        let second_reminder = helper
            .create_reminder(
                user.get_token(),
                "second_reminder",
                "second test reminder",
                vec![created_category.id.clone()],
                Priority::Medium,
            )
            .await
            .expect("Failed to create a second reminder");

        // List all reminders
        let reminders = helper
            .list_reminders(user.get_token(), None)
            .await
            .expect("Failed to get a list of reminders");
        assert_eq!(reminders.len(), 2);
        assert_eq!(reminders[0], created_reminder);
        assert_eq!(reminders[1], second_reminder);

        // List all reminders which use the first category
        let list_filter_to_first_category = helper
            .list_reminders(user.get_token(), Some(vec![created_category.id.clone()]))
            .await
            .expect("Failed to get a list of reminders filtered to one category");
        assert_eq!(list_filter_to_first_category.len(), 2);
        assert_eq!(list_filter_to_first_category[0], created_reminder);
        assert_eq!(list_filter_to_first_category[1], second_reminder);

        // List all reminders which use the second category
        let list_filter_to_second_category = helper
            .list_reminders(user.get_token(), Some(vec![second_category.id.clone()]))
            .await
            .expect("Failed to get a list of reminders filtered to one category");
        assert_eq!(list_filter_to_second_category.len(), 1);
        assert_eq!(list_filter_to_second_category[0], created_reminder);

        // List all reminders which use a category that doesn't exist
        let list_filter_to_unused_category = helper
            .list_reminders(user.get_token(), Some(vec!["aaaaaaaaaaaaaaaaaaaaaaaa".to_string()]))
            .await
            .expect("Failed to get a list of reminders filtered to a category that does not exist");
        assert_eq!(list_filter_to_unused_category.len(), 0);

        // Try to update a reminder with no data, which should fail
        let bad_update_data = UpdateReminderSchema {
            name: None,
            description: None,
            categories: None,
            priority: None,
        };
        match helper
            .update_reminder_helper(user.get_token(), reminders[0].id.clone(), bad_update_data)
            .await
        {
            Ok(_) => panic!("Updating a category with no update data should fail."),
            Err((status_code, _msg)) => assert_eq!(
                status_code,
                StatusCode::BAD_REQUEST,
                "Trying to update a category with no data should 400"
            ),
        };

        // Update a reminder
        let update_data = UpdateReminderSchema {
            name: None,
            description: Some("This is a new description".to_owned()),
            categories: None,
            priority: None,
        };
        let update_reminder_res = helper
            .update_reminder_helper(user.get_token(), reminders[0].id.clone(), update_data)
            .await
            .expect("Failed to update a reminder");
        assert_eq!(update_reminder_res.name.as_str(), reminder_name);
        assert_eq!(update_reminder_res.description.as_str(), "This is a new description");

        // Update a reminder while changing both the name and categories fields
        let multiple_updates = UpdateReminderSchema {
            name: Some("new name".to_owned()),
            description: None,
            categories: Some(vec![created_category.id.clone()]),
            priority: None,
        };
        let second_update = helper
            .update_reminder_helper(user.get_token(), reminders[0].id.clone(), multiple_updates)
            .await
            .expect("Failed to update a reminder");
        assert_eq!(second_update.categories, vec![created_category.id.clone()]);
        assert_eq!(second_update.name.as_str(), "new name");

        // Update the priority
        let priority_update = UpdateReminderSchema {
            name: None,
            description: None,
            categories: None,
            priority: Some(Priority::VeryHigh),
        };
        let update_priority = helper
            .update_reminder_helper(user.get_token(), reminders[0].id.clone(), priority_update)
            .await
            .expect("Failed to update a reminders priority");
        assert_eq!(update_priority.priority, Priority::VeryHigh);

        // Try to update a reminder with invalid data
        // TODO: update_reminder_helper above should take a Value so I can just give it whatever data i want, and then
        //       I should use that here rather than a raw put_request
        let reminder_id = reminders[0].id.clone();
        let update_path = format!("/reminders/{reminder_id}");
        let bad_update_data = json!({"bad_field": 5});
        match helper
            .put_request::<serde_json::Value, Reminder>(update_path.as_str(), bad_update_data, user.get_token())
            .await
        {
            Ok(_) => panic!("Updating a reminder with invalid data should fail."),
            Err((status_code, _msg)) => assert_eq!(
                status_code,
                StatusCode::BAD_REQUEST,
                "Trying to update a reminder with invalid body data should 400"
            ),
        };

        // Delete a reminder
        helper
            .delete_reminder_helper(user.get_token(), reminders[0].id.clone())
            .await
            .expect("Failed to delete a reminder");

        // List reminders, there should only be one now
        let reminders_again = helper
            .list_reminders(user.get_token(), None)
            .await
            .expect("Failed to get a list of reminders");
        assert_eq!(reminders_again.len(), 1);
    }

    #[tokio::test]
    async fn category_crud() {
        let helper = TestHelper::init().await;

        let user = TestUser::new(&helper, Some("foo"), Some("foo")).await;

        // Create a category
        let category_slug = "test_category";
        let created_category = helper
            .create_category(user.get_token(), category_slug, category_slug)
            .await
            .expect("Failed to create a new category");
        assert_eq!(created_category.slug.as_str(), category_slug);
        assert_eq!(created_category.name.as_str(), category_slug);
        assert_eq!(created_category.user_id, user.user_id);

        // Try to create a category that already exists
        match helper.create_category(user.get_token(), category_slug, category_slug).await {
            Ok(_) => panic!("Creating a category with a duplicate slug should fail"),
            Err((status_code, _msg)) => assert_eq!(
                status_code,
                StatusCode::BAD_REQUEST,
                "Creating a category with a duplicate slug should 400"
            ),
        };

        // Create a second category
        let second_category_slug = "second_category";
        helper
            .create_category(user.get_token(), second_category_slug, second_category_slug)
            .await
            .expect("Failed to create a new category");

        // Get all categories
        let categories = helper
            .get_categories(user.get_token())
            .await
            .expect("Failed to get categories for a user");
        assert_eq!(categories.len(), 2);
        assert_eq!(categories[0].user_id, user.user_id);
        assert_eq!(categories[1].user_id, user.user_id);

        // Delete a category
        helper
            .delete_category_by_id(user.get_token(), categories[1].id.clone())
            .await
            .expect("Failed to delete category by id");

        // Try to delete a category that was already deleted
        match helper.delete_category_by_id(user.get_token(), categories[1].id.clone()).await {
            Ok(_) => panic!("Deleting a category that does not exist should fail"),
            Err((status_code, _msg)) => assert_eq!(
                status_code,
                StatusCode::NOT_FOUND,
                "Trying to delete a category that no longer exists should 404"
            ),
        };
    }
}
