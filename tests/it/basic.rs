use std::collections::HashSet;

use serde_json::json;

use crate::common::{
    TestContextBuilder,
    api::{
        ErrorResponse, HelloResponse, TaskExitNotification, TaskListResponse,
        TaskSendSignalResponse, TaskSetSubscribeResponse, TaskStartResponse,
    },
    running_app,
};

#[tokio::test]
async fn invalid_unix_socket() {
    let invalid_path = "/proc/invalid_path";
    let err = TestContextBuilder::new()
        .adjust_cli_args(|args| {
            args.unix_socket_path = invalid_path.into();
        })
        .build()
        .unwrap_err();
    assert!(err.to_string().contains("opening unix socket"));
}

#[tokio::test]
#[should_panic(expected = "Application is dropped")]
async fn application_dropped_without_shutdown_panics() {
    let _ = TestContextBuilder::new().build().unwrap();
}

#[tokio::test]
#[should_panic(expected = "custom panic")]
async fn application_doesnt_double_panic_if_already_panicking() {
    let _ctx = TestContextBuilder::new().build().unwrap();
    panic!("custom panic")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn error_reading_from_client() {
    let (ctx, mut client) = running_app().await;
    client.send_str("invalid\n").await.unwrap();
    assert!(client.is_disconnected().await);

    ctx.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn missing_empty_line_between_header_and_body() {
    let (ctx, mut client) = running_app().await;
    let request = json![{
        "jsonrpc":"2.0",
        "id":123,
        "method":"task.start",
        "params":{
            "executable": "ls"
        }
    }]
    .to_string();
    let msg = format!("Content-Length: {}{request}\n", request.len());
    client.send_str(&msg).await.unwrap();
    assert!(client.is_disconnected().await);

    ctx.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn invalid_json() {
    let (ctx, mut client) = running_app().await;

    client.send_msg("{").await.unwrap();
    let response: ErrorResponse = client.read_struct().await.unwrap();
    assert!(response.id.is_none());
    assert_eq!(response.error.code, -32700);

    ctx.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn invalid_jsonrpc_version() {
    let (ctx, mut client) = running_app().await;

    let invalid_request = json!({ // id is missing
        "jsonrpc":"1.0",
        "method":"task.start",
        "id": 123,
        "params":{
            "executable": "ls"
        }
    });
    client.send_json(&invalid_request).await.unwrap();
    let response: ErrorResponse = client.read_struct().await.unwrap();
    assert_eq!(response.id, None);
    assert_eq!(response.error.code, -32600);
    assert!(response.error.data.unwrap().contains("jsonrpc"));

    ctx.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn invalid_request() {
    let (ctx, mut client) = running_app().await;

    let invalid_request = json!({ // id is missing
        "jsonrpc":"2.0",
        "method":"task.start",
        "params":{
            "executable": "ls"
        }
    });
    client.send_json(&invalid_request).await.unwrap();
    let response: ErrorResponse = client.read_struct().await.unwrap();
    assert_eq!(response.id, None);
    assert_eq!(response.error.code, -32600);
    assert!(response.error.data.unwrap().contains("id"));

    ctx.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn invalid_method() {
    let (ctx, mut client) = running_app().await;

    let id = 123;
    let invalid_request = json!({
        "jsonrpc":"2.0",
        "id": id,
        "method":"task.invalid_method",
        "params":{
            "executable": "ls"
        }
    });
    client.send_json(&invalid_request).await.unwrap();
    let response: ErrorResponse = client.read_struct().await.unwrap();
    assert_eq!(response.id, Some(id));
    assert_eq!(response.error.code, -32601);

    ctx.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn invalid_params() {
    let (ctx, mut client) = running_app().await;

    let id = 123;
    let invalid_request = json!({
        "jsonrpc":"2.0",
        "id": id,
        "method":"task.start",
        "params":{
            "executable": "ls",
            "invalid_param": "invalid_value"
        }
    });
    client.send_json(&invalid_request).await.unwrap();
    let response: ErrorResponse = client.read_struct().await.unwrap();
    assert_eq!(response.id, Some(id));
    assert_eq!(response.error.code, -32602);

    ctx.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn running_task_survives_client_disconnect() {
    let (ctx, mut client) = running_app().await;

    client.task_start("cat", &[], true).await.unwrap();

    let response: TaskStartResponse = client.read_struct().await.unwrap();
    assert_eq!(response.id, client.last_id());
    let task_id = response.result.task_id;

    drop(client);
    let mut client = ctx.make_client().await;

    client.set_subscribe(task_id, true, true).await.unwrap();
    let response: TaskSetSubscribeResponse = client.read_struct().await.unwrap();
    assert_eq!(response.id, client.last_id());

    let signal = 9;
    client.send_signal(task_id, signal).await.unwrap();

    let last_id = client.last_id();
    client
        .expect_unordered()
        .message(move |r: TaskSendSignalResponse| r.id == last_id)
        .message(move |e: TaskExitNotification| {
            e.params.task_id == task_id && e.params.signal.map_or_else(|| false, |s| s == signal)
        })
        .check()
        .await
        .unwrap();

    ctx.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn hello_api() {
    let (ctx, mut client) = running_app().await;

    client.hello().await.unwrap();

    let response: HelloResponse = client.read_struct().await.unwrap();
    assert_eq!(response.id, client.last_id());
    assert_eq!(response.result.server_version, env!("CARGO_PKG_VERSION"));

    ctx.shutdown().await;
}

#[tokio::test]
async fn finished_tasks_capacity_limits_number_of_stored_finished_tasks() {
    let capacity = 2;
    let ctx = TestContextBuilder::new()
        .adjust_cli_args(|c| {
            c.finished_tasks_capacity = capacity;
        })
        .build()
        .unwrap();
    ctx.spawn_app_run();
    let mut client = ctx.make_client().await;

    let mut task_ids = Vec::new();

    for _ in 0..capacity + 1 {
        client.task_start("echo", &["hello"], false).await.unwrap();
        let response: TaskStartResponse = client.read_struct().await.unwrap();
        assert_eq!(response.id, client.last_id());
        let notification: TaskExitNotification = client.read_struct().await.unwrap();
        assert_eq!(notification.params.task_id, response.result.task_id);
        task_ids.push(response.result.task_id);
    }
    let mut task_ids: HashSet<_> = [task_ids[1], task_ids[2]].into();

    client.task_list().await.unwrap();
    let list: TaskListResponse = client.read_struct().await.unwrap();
    assert_eq!(list.id, client.last_id());
    assert_eq!(list.result.tasks.len(), capacity);
    assert!(list.result.tasks.iter().all(|t| t.status == "finished"));
    assert!(task_ids.remove(&list.result.tasks[0].task_id));
    assert!(task_ids.remove(&list.result.tasks[1].task_id));

    ctx.shutdown().await;
}
