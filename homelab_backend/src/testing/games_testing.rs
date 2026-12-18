#[cfg(test)]
mod games_testing {
    use hyper::StatusCode;

    use crate::{
        models::games::validation::{CreateConnectionCategorySchema, CreateConnectionGameSchema},
        testing::{TestHelper, TestUser},
    };

    #[tokio::test]
    async fn connections_crud() {
        let helper = TestHelper::init().await;

        let user = TestUser::new(&helper, Some("foo"), Some("foo")).await;
        let user_two = TestUser::new(&helper, Some("second"), Some("second")).await;

        let connection_categories = [
            CreateConnectionCategorySchema {
                category_clues: ["foo".to_string(), "bar".to_string(), "baz".to_string(), "bash".to_string()],
                category_name: "first".to_string(),
            },
            CreateConnectionCategorySchema {
                category_clues: ["foo".to_string(), "bar".to_string(), "baz".to_string(), "bash".to_string()],
                category_name: "second".to_string(),
            },
            CreateConnectionCategorySchema {
                category_clues: ["foo".to_string(), "bar".to_string(), "baz".to_string(), "bash".to_string()],
                category_name: "third".to_string(),
            },
            CreateConnectionCategorySchema {
                category_clues: ["foo".to_string(), "bar".to_string(), "baz".to_string(), "bash".to_string()],
                category_name: "fourth".to_string(),
            },
        ];

        // Create a connections game
        let data = CreateConnectionGameSchema {
            connection_categories: connection_categories.clone(),
            puzzle_name: "Test Puzzle".to_string(),
        };
        let connection_game = helper
            .create_connections_game(user.get_token(), &data)
            .await
            .expect("Failed to create a connections game");
        assert_eq!(connection_game.author_id, user.user_id);
        assert_eq!(connection_game.puzzle_name, "Test Puzzle");

        // Try to create a connections game with a duplicate slug
        match helper.create_connections_game(user.get_token(), &data).await {
            Ok(_) => panic!("Creating a connections game with a duplicate slug should fail"),
            Err((status_code, _msg)) => assert_eq!(
                status_code,
                StatusCode::BAD_REQUEST,
                "Creating a connection game with a duplicate slug should 400"
            ),
        }

        // Create a second connections game
        let second_data = CreateConnectionGameSchema {
            connection_categories: connection_categories.clone(),
            puzzle_name: "Second Test Puzzle".to_string(),
        };
        let _second_connections_game = helper
            .create_connections_game(user.get_token(), &second_data)
            .await
            .expect("Failed to create a connections game");

        // Create a connections game as a second user
        let other_user_data = CreateConnectionGameSchema {
            connection_categories: connection_categories.clone(),
            puzzle_name: "Other User Test Puzzle".to_string(),
        };
        let other_user_connections_game = helper
            .create_connections_game(user_two.get_token(), &other_user_data)
            .await
            .expect("Failed to create a connections game");

        // List "my" connections games for the first user, there should be two
        let my_connections_games = helper
            .list_connections_games(user.get_token(), true)
            .await
            .expect("Failed to get connections games for 'me'");
        assert_eq!(my_connections_games.len(), 2);
        assert_eq!(my_connections_games[0].author_id, user.user_id);
        assert_eq!(my_connections_games[1].author_id, user.user_id);

        // List all connections games for other users as the first user, there should be one
        let other_connections_games = helper
            .list_connections_games(user.get_token(), false)
            .await
            .expect("Failed to get connections games for other users");
        assert_eq!(other_connections_games.len(), 1);
        assert_eq!(other_connections_games[0].author_id, user_two.user_id);

        // Try to get a game to play that doesn't exist
        match helper.get_game_to_play(user.get_token(), "i-dont-exist").await {
            Ok(_) => panic!("Getting a connections game with a nonexistent slug should fail"),
            Err((status_code, _msg)) => assert_eq!(
                status_code,
                StatusCode::NOT_FOUND,
                "Getting a connections game with a nonexistent slug should 404"
            ),
        }

        // Get a connections game to play, this should give us 16 scrambled words
        let play_game = helper
            .get_game_to_play(user.get_token(), other_user_connections_game.slug.as_str())
            .await
            .expect("Failed to get a connections game to play");
        assert_eq!(play_game.scrambled_clues.len(), 16);

        // Try to solve a row with an incorrect solution
        let bad_guess = ["wrong".to_string(), "wrong".to_string(), "wrong".to_string(), "wrong".to_string()];
        let bad_guess_response = helper
            .try_connections_solution(user.get_token(), other_user_connections_game.slug.as_str(), bad_guess)
            .await
            .expect("Failed to attempt an incorrect guess for a connections game row");
        assert_eq!(bad_guess_response.row_name, None);
        assert_eq!(bad_guess_response.correct_guess, false);

        // Solve a row with a correct solution
        let good_guess = connection_categories[0].category_clues.clone();
        let good_guess_category_name = connection_categories[0].category_name.clone();
        let good_guess_response = helper
            .try_connections_solution(user.get_token(), other_user_connections_game.slug.as_str(), good_guess)
            .await
            .expect("Failed to attempt a correct guess for a connections game row");
        assert_eq!(good_guess_response.row_name, Some(good_guess_category_name));
        assert_eq!(good_guess_response.correct_guess, true);
    }
}
