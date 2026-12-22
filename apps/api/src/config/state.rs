use scambuster_core::ReportService;

/// Shared state handed to every handler via `State<AppState>`.
#[derive(Clone)]
pub struct AppState {
    pub reports: ReportService,
}
