//! Conformance 契约测试（E7）：`easybot-adapter-kit::conformance` 的共享断言
//! （身份 / 能力声明 / 初始状态 / init 幂等 / disconnect 幂等 / retry_transport 安全 …）。
//!
//! 发布门禁：CI 里 `cargo test --test conformance` 不通过不得发布 Release。
//! 运行：cargo test --test conformance

use easybot_adapter_kit::conformance::{run_all, sample_config};

#[tokio::test]
async fn conformance_contract() {
    run_all(
        || Box::new(easybot_hello_adapter::HelloAdapter::new()),
        sample_config(),
    )
    .await;
}
