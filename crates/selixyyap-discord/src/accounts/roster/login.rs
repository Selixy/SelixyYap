use crate::api::{Api, Refused};

pub async fn accepted(api: &Api, id: &str) -> bool {
    match api.me().await {
        Ok(user) => user.id == id,
        Err(error) => !error
            .downcast_ref::<Refused>()
            .is_some_and(|Refused(status)| matches!(status.as_u16(), 401 | 403)),
    }
}
