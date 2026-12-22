//! Banks, next steps and fictional examples. The same for everyone.

use axum::Json;
use scambuster_contracts::{BankDto, DemonstrationDto, DetailsResponse, GuidanceDto, ListResponse};
use scambuster_core::{BANKS, demonstrations};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::config::AppState;
use crate::routes::convert;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_banks))
        .routes(routes!(get_guidance))
        .routes(routes!(list_demonstrations))
}

fn list<T>(items: Vec<T>) -> Json<ListResponse<T>> {
    let total = u64::try_from(items.len()).unwrap_or(u64::MAX);
    Json(ListResponse { items, total })
}

#[utoipa::path(
    get,
    path = "/api/v1/banks",
    tag = "guidance",
    responses((status = OK, description = "Banks with verified contacts", body = ListResponse<BankDto>))
)]
pub async fn list_banks() -> Json<ListResponse<BankDto>> {
    list(BANKS.iter().map(convert::bank).collect())
}

#[utoipa::path(
    get,
    path = "/api/v1/guidance",
    tag = "guidance",
    responses((status = OK, description = "Next steps and official channels", body = DetailsResponse<GuidanceDto>))
)]
pub async fn get_guidance() -> Json<DetailsResponse<GuidanceDto>> {
    Json(DetailsResponse {
        data: convert::guidance(),
    })
}

#[utoipa::path(
    get,
    path = "/api/v1/demonstrations",
    tag = "guidance",
    responses((status = OK, description = "Fictional examples", body = ListResponse<DemonstrationDto>))
)]
pub async fn list_demonstrations() -> Json<ListResponse<DemonstrationDto>> {
    list(
        demonstrations()
            .into_iter()
            .map(convert::demonstration)
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;

    use crate::helpers::testing::{app, get, post};

    #[tokio::test]
    async fn lists_banks_with_their_sources() {
        let response = get(app(), "/api/v1/banks").await;
        assert_eq!(response.status, StatusCode::OK);
        assert_eq!(response.body["total"], 3);
        assert_eq!(
            response.body["items"][0]["website"],
            "https://www.sbi.bank.in"
        );
        assert!(response.body["items"][0]["source"].is_string());
    }

    #[tokio::test]
    async fn starts_with_the_most_urgent_guide() {
        let response = get(app(), "/api/v1/guidance").await;
        let data = &response.body["data"];
        assert_eq!(data["guides"][0]["situation"], "lostMoney");
        assert_eq!(data["channels"][0]["phone"], "1930");
        assert_eq!(data["meanings"][1]["term"], "Suspected");
    }

    #[tokio::test]
    async fn an_example_can_be_sent_to_the_preview_as_it_is() {
        let examples = get(app(), "/api/v1/demonstrations").await;
        let items = examples.body["items"].as_array().expect("a list");
        assert_eq!(items.len(), 3);
        for example in items {
            let preview = post(app(), "/api/v1/reports/preview", &example["report"]).await;
            assert_eq!(preview.status, StatusCode::OK, "{}", example["id"]);
        }
    }
}
