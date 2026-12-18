use crate::models::games::{ConnectionGame, MinimalConnectionsGame, PlayConnectionGame, TrySolveRow, validation::CreateConnectionGameSchema};
use crate::testing::TestHelper;
use axum::http::StatusCode;
use serde_json::json;

impl TestHelper {
    pub async fn create_connections_game(
        &self,
        token: &str,
        connection_game: &CreateConnectionGameSchema,
    ) -> Result<ConnectionGame, (StatusCode, String)> {
        let data = json!(connection_game);
        self.post_request("/games/connections", data, Some(token)).await
    }

    pub async fn list_connections_games(&self, token: &str, my_connections_games: bool) -> Result<Vec<MinimalConnectionsGame>, (StatusCode, String)> {
        let uri = match my_connections_games {
            true => "/games/connections/mine",
            false => "/games/connections",
        };
        self.get_request(uri, token).await
    }

    pub async fn get_game_to_play(&self, token: &str, game_slug: &str) -> Result<PlayConnectionGame, (StatusCode, String)> {
        let path = format!("/games/connections/play/{game_slug}");
        self.get_request(path.as_str(), token).await
    }

    pub async fn try_connections_solution(&self, token: &str, game_slug: &str, guess: [String; 4]) -> Result<TrySolveRow, (StatusCode, String)> {
        let path = format!("/games/connections/play/{game_slug}/try_solve");
        let data = json!(guess);
        self.put_request(path.as_str(), data, token).await
    }
}
