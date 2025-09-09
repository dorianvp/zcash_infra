mod common;
use common::*;
use zcash_services_core::{Indexer, Validator};

#[tokio::test]
async fn localnet_launches_both_services() {
    let backend = MockBackend::default();
    let net: Net = Net::launch(9000, 8232, &backend).await.expect("launch");
    assert_eq!(net.indexer().port(), 9000);
    assert_eq!(net.validator().rpc_port(), 8232);
}

#[tokio::test]
async fn error_propagates() {
    let backend = MockBackend {
        fail_on: Some("validator"),
        ..Default::default()
    };
    let err = Net::launch(1, 2, &backend).await.unwrap_err();
    matches!(err, zcash_services_core::InfraError::Process(_));
}
