use std::sync::Arc;

use crate::{ServiceError, SimulationRequest, SimulationService, UnimplementedSimulationService};

fn request() -> SimulationRequest {
    SimulationRequest {
        team_a_id: "alpha".to_string(),
        team_b_id: "beta".to_string(),
        duration_seconds: 90.0,
        timestep: 0.05,
        seed: None,
        temperature: 20.0,
    }
}

#[test]
fn unimplemented_service_accepts_request_and_reports_not_implemented() {
    let service: Arc<dyn SimulationService> = Arc::new(UnimplementedSimulationService);

    let result = futures::executor::block_on(service.run_match(request()));

    assert!(
        matches!(result, Err(ServiceError::NotImplemented(_))),
        "expected NotImplemented error, got {result:?}"
    );
}
