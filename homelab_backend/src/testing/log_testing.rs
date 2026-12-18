#[cfg(test)]
mod log_testing {
    use crate::testing::TestHelper;

    #[tokio::test]
    async fn log_generation() {
        let helper = TestHelper::init().await;

        let user_one_username = "foo";
        let user_one_password = "bar";

        let user_two_username = "two";
        let user_two_password = "two";

        // Create a user
        helper.create_user(user_one_username, user_one_password).await.unwrap();

        // Generate logs with our user
        let token = helper.auth_user(user_one_username, user_one_password).await.unwrap();
        let user = helper.get_user_me(token.as_str()).await.unwrap();
        helper.get_user_me(token.as_str()).await.unwrap();

        // Run the log generation task manually rather than waiting for it
        {
            helper
                .task_manager
                .lock()
                .expect("Failed to get task manager mutex lock")
                .run_logs_task()
                .await;
        }

        // Get logs
        let logs = helper.get_logs_for_user(token.as_str()).await.unwrap();

        // Verify that the logs look correct
        assert_eq!(logs.len(), 2);
        assert_eq!(logs[0].uri.as_str(), "/api/users/me");
        assert_eq!(logs[0].method.as_str(), "GET");
        assert_eq!(logs[0].user_id, user.id);

        // Create a second user
        helper.create_user(user_two_username, user_two_password).await.unwrap();

        // Generate logs with the second user
        let token_two = helper.auth_user(user_two_username, user_two_password).await.unwrap();
        let user_two = helper.get_user_me(token_two.as_str()).await.unwrap();

        // Run the log generation task manually rather than waiting for it
        {
            helper
                .task_manager
                .lock()
                .expect("Failed to get task manager mutex lock")
                .run_logs_task()
                .await;
        }

        // Get logs for the second user
        let logs = helper.get_logs_for_user(token_two.as_str()).await.unwrap();

        // Verify that the logs look correct
        assert_eq!(logs.len(), 1);
        assert_eq!(logs[0].user_id, user_two.id);
    }
}
