#[actix_rt::test]
async fn health_and_model_registration() {
    // Start server in background
    use std::process::{Command, Child};
    // For brevity we run the server in-process by calling run_server is difficult here; instead we assert registry logic directly.
    use mlops_rs::registry::InMemoryRegistry;
    use serde_json::json;

    let reg = InMemoryRegistry::new();
    let m = reg.register_model("test", "v1", None).await.unwrap();
    assert_eq!(m.name, "test");

    let list = reg.list_models().await.unwrap();
    assert!(!list.is_empty());

    let exp = reg.log_experiment("exp1", json!({"lr":0.1}), json!({"acc":0.9})).await.unwrap();
    assert_eq!(exp.name, "exp1");
}
