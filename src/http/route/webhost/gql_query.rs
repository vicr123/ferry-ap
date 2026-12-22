use async_graphql::Object;

pub struct WebhostQuery;

#[Object]
impl WebhostQuery {
    async fn seed(&self, seed: String) -> async_graphql::Result<&'static str> {
        Err(anyhow::anyhow!("Error Message").into())
    }
}