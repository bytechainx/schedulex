# Changelog — schedulex

本文件记录 `schedulex` 的用户可见变更，遵循 [Keep a Changelog](https://keepachangelog.com/)
与 [Semantic Versioning](https://semver.org/)。

本仓库代码自 `xhyper.rs` 的 `crates/infra/schedulex` 抽取而来（抽取时点为 `0.1.6`）。
该工程内的版本线不在本文件中延续，本仓库从 `0.1.0` 重新起算。

## [Unreleased]

### 新增

- 特性 002：`tests/tdd_contracts.rs`（覆盖公开接口契约全部 10 个入口的行为契约 +
  TDD-PROBE 变异探测表）、`tests/sdd_spec.rs`（`docs/标准.md` 全部 4 个 `##` 章节的
  可执行断言）、`tests/aidd_boundary.rs`（8 条经复核的 AI 生成对抗 / 边界用例）。
- `ScheduleError::JobPanicked` 变体：Job 回调 panic 被 `tick` 捕获后的失败记录
  （枚举已是 `#[non_exhaustive]`，新增变体向后兼容）。
- `TickResult` 新增字段 `clock_regressed: bool`（时钟回退告警）与
  `missed: usize`（回退 tick 中被跳过的到期 Job 数）。附加字段，`Default`
  为零值 / false，读取 `fired` / `errors` 的既有代码不受影响。

### 变更

- `JobRunner::tick` 不再向宿主传播 Job panic：panic 经 `catch_unwind` 捕获，
  记为该 Job 本次失败（`ScheduleError::JobPanicked`）、推进触发状态，同 tick
  后续 Job 继续执行——单个第三方 Job 的 bug 不再中止整轮调度。默认 panic hook
  的 stderr 噪声保持不变（本 crate 不引入全局 hook 副作用）。
  迁移：依赖「panic 传播」的宿主改查 `TickResult::errors` 中的 `JobPanicked`。
- 时钟回退（`now_ms` 小于上次 tick，如 NTP 回拨）不再静默：既有「不执行、
  不推进基线」契约保持不变，但 `tick` 返回 `clock_regressed = true` 并计数
  `missed`，宿主可据此告警。回退期间到期的任务不会被静默丢弃——时钟重新
  追上其触发时刻后，仍由后续 tick 按原策略触发（行为策略：回退期间一律
  不执行，可观测性先行）。

## [0.1.1] - 2026-12-24

### 维护

- 对齐 BeautifulRust lint 基线（`15c4036`）。
- 升级 CI 模板；本次发布区间没有新增业务功能提交。

## [0.1.0] - 2026-09-21

### 新增

- 从 `xhyper.rs` 抽取为独立 crate：零依赖、std-only。
- `Scheduler` 任务 ID 登记表，以及 `normalize_task_id` / `validate_task_id` /
  `is_debug_label` / `debug_label` / `MAX_ID_LEN` 等 ID 治理函数。
- `Schedule` / `CronParsed` / `parse_cron_expr` / `cron_matches`：`Once`、`FixedDelay`
  与最小 cron 分钟子集。
- `JobRunner` / `Job` / `JobId` / `JobMeta` / `TickResult`：宿主显式 `tick(now_ms)` 驱动的
  确定性运行器，无序、无墙钟、无后台线程。
- 批量面 `schedule_checked_many` / `schedule_filtering` 与统计面 `stats` / `RegistryStats` /
  `utilization` / `is_busy` / `over_soft_threshold` / `status_line`。
- 统一错误类型 `ScheduleError` 与别名 `ScheduleResult`。

### 变更

- `cron_matches` 中的 `u64::is_multiple_of` 改写为等价的取模判断，
  使 MSRV 不再受该 API 的引入版本约束。

### 说明

不提供真实墙钟、后台线程、async runtime、持久化恢复、misfire 策略、分布式 lease
或完整 cron / 时区支持。本 crate 是调度原语，不是生产调度平台。
