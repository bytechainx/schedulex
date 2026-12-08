#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::print_stdout // 示例程序需向标准输出打印演示结果
)]
//! 批量登记（仍无定时触发）。
use schedulex::{schedule_checked_many, stats, Scheduler};

fn main() {
    let mut s = Scheduler::new();
    schedule_checked_many(&mut s, &["job-a", "job-b"]).expect("ok");
    println!("len={}", stats(&s).len);
    assert_eq!(s.len(), 2, "批量登记后应包含 2 个 ID");
}
