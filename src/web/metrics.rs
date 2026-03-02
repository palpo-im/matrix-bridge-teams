use salvo::prelude::*;
use serde::Serialize;

#[derive(Clone)]
pub struct MetricsHandler;

impl MetricsHandler {
    pub fn new() -> Self {
        Self
    }
}

#[handler]
impl MetricsHandler {
    #[handler]
    pub async fn metrics(&self, _req: &mut Request, _depot: &mut Depot, res: &mut Response) {
        let metrics = MetricsResponse {
            messages_bridge_total: 0,
            messages_bridge_teams_to_matrix: 0,
            messages_bridge_matrix_to_teams: 0,
            errors_total: 0,
            uptime_seconds: 0,
        };

        res.render(Text::Plain(prometheus_format(&metrics)));
    }
}

#[derive(Serialize)]
struct MetricsResponse {
    messages_bridge_total: u64,
    messages_bridge_teams_to_matrix: u64,
    messages_bridge_matrix_to_teams: u64,
    errors_total: u64,
    uptime_seconds: u64,
}

fn prometheus_format(metrics: &MetricsResponse) -> String {
    format!(
        r#"# HELP messages_bridge_total Total number of messages bridged
# TYPE messages_bridge_total counter
messages_bridge_total {}

# HELP messages_bridge_teams_to_matrix Number of messages bridged from Teams to Matrix
# TYPE messages_bridge_teams_to_matrix counter
messages_bridge_teams_to_matrix {}

# HELP messages_bridge_matrix_to_teams Number of messages bridged from Matrix to Teams
# TYPE messages_bridge_matrix_to_teams counter
messages_bridge_matrix_to_teams {}

# HELP errors_total Total number of errors
# TYPE errors_total counter
errors_total {}

# HELP uptime_seconds Bridge uptime in seconds
# TYPE uptime_seconds gauge
uptime_seconds {}
"#,
        metrics.messages_bridge_total,
        metrics.messages_bridge_teams_to_matrix,
        metrics.messages_bridge_matrix_to_teams,
        metrics.errors_total,
        metrics.uptime_seconds
    )
}
