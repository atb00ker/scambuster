//! What the pages show: banks, official channels and next steps. The same for everyone.

use axum::Json;
use scambuster_contracts::{DetailsResponse, GuidanceDto};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::config::AppState;
use crate::routes::convert;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(get_guidance))
}

#[utoipa::path(
    get,
    path = "/api/v1/guidance",
    tag = "guidance",
    responses((status = OK, description = "Banks, official channels and next steps", body = DetailsResponse<GuidanceDto>))
)]
pub async fn get_guidance() -> Json<DetailsResponse<GuidanceDto>> {
    Json(DetailsResponse {
        data: convert::guidance(),
    })
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use serde_json::Value;

    use crate::helpers::testing::{app, get};

    #[tokio::test]
    async fn returns_banks_channels_and_guides() {
        let response = get(app(), "/api/v1/guidance").await;
        assert_eq!(response.status, StatusCode::OK);
        let data = &response.body["data"];
        assert_eq!(data["banks"][0]["name"], "State Bank of India");
        assert_eq!(data["channels"][0]["contact"], Value::Null);
        assert_eq!(data["channels"][1]["contact"]["label"], "cybercrime.gov.in");
        assert_eq!(data["guides"].as_array().map(Vec::len), Some(3));
        assert_eq!(data["daysKept"], 90);
    }
}
