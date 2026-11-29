//! 横断ユーティリティ。各 commands / db / logic から共通利用される薄い helper を集約する。
//!
//! - [`logging`]: `[LEVEL][module]` 接頭辞付き eprintln ヘルパーと PII redact。
//! - [`errors`]: コマンド/DB 層のエラー整形ヘルパー (`StellaRecord` 流の `command_err`)。

pub mod errors;
pub mod logging;
