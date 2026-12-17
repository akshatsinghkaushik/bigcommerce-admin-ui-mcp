//! One real chat turn: the model is given the manager's tools and has to use
//! them. Runs only with BC_E2E=1, a running llama-server and a signed-in store,
//! because it drives the control panel for real.

#[path = "../src/mcp.rs"]
mod mcp;
#[path = "../src/live.rs"]
mod live;
#[path = "../src/llama.rs"]
mod llama;
#[path = "../src/agent.rs"]
mod agent;

use std::path::PathBuf;

fn manager_binary() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/release/bigcommerce-manager")
}

fn enabled() -> bool {
    std::env::var("BC_E2E").as_deref() == Ok("1")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_model_uses_the_tools() {
    if !enabled() {
        eprintln!("skipped: set BC_E2E=1 with llama-server running and a signed-in store");
        return;
    }
    let manager = mcp::Manager::new(manager_binary(), None);
    let mut history = Vec::new();
    let (reply, steps) = agent::run_turn(&manager, &mut history, "Where am I? Use bc_status and tell me the store and section.")
        .await
        .expect("the turn should complete");
    assert!(!steps.is_empty(), "the model should have called at least one tool");
    assert!(
        steps.iter().any(|s| s.tool == "bc_status" || s.tool == "bc_page"),
        "expected a status or page read, got {:?}",
        steps.iter().map(|s| &s.tool).collect::<Vec<_>>()
    );
    assert!(!reply.trim().is_empty(), "the model should answer in words");
    eprintln!("reply: {reply}");
    eprintln!("steps: {}", agent::describe(&steps));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_model_completes_a_multi_step_action() {
    if !enabled() {
        return;
    }
    let manager = mcp::Manager::new(manager_binary(), None);
    let mut history = Vec::new();
    let (reply, steps) = agent::run_turn(
        &manager,
        &mut history,
        "Go to the products list, filter it to items with sample in the name, and tell me how many rows came back. Do not change any product.",
    )
    .await
    .expect("the turn should complete");
    let tools: Vec<&str> = steps.iter().map(|s| s.tool.as_str()).collect();
    eprintln!("steps: {tools:?}");
    eprintln!("reply: {reply}");
    assert!(tools.contains(&"bc_goto") || tools.contains(&"bc_page"), "should have navigated or read");
    assert!(
        tools.contains(&"bc_type") || tools.contains(&"bc_click") || tools.contains(&"bc_query"),
        "should have acted on the list, got {tools:?}"
    );
    assert!(steps.iter().all(|s| s.tool.starts_with("bc_")), "only manager tools are allowed");
}

#[test]
fn the_live_view_reads_the_current_run() {
    if !enabled() {
        return;
    }
    let state = live::state();
    // A run may not have started yet; what matters is that the shape is stable
    // and the app can render it without panicking.
    assert!(state.get("steps").is_some());
    assert!(state.get("counts").is_some());
}
