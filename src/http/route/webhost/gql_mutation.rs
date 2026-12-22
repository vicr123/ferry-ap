use async_graphql::Object;

pub struct WebhostMutation;

#[Object]
impl WebhostMutation {
    async fn seed(&self, seed: String) -> async_graphql::Result<String> {
        Ok(seed)
    }
}