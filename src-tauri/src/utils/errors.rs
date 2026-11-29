//! コマンド層 / DB 層で繰り返し書かれる「context: err」整形を一箇所に集約する。
//!
//! `StellaRecord` の `utils::command_*_err` パターンを Mira にも移植したもの。
//! 利点:
//! - `map_err(|e| format!("メモの保存に失敗しました: {e}"))` のような
//!   inline format! の重複を減らし、文言の表記揺れを防ぐ。
//! - ログ出力 + UI 向けエラー文字列の整形を 1 行で書けるので、各 `#[tauri::command]`
//!   ハンドラの可読性が上がる (`map_err(db_err("journal", "メモの保存に失敗しました"))`)。
//!
//! 既存の `logging::log_error("module", &format!(...))` + `"...".to_string()`
//! 二行パターンを順次これらに置き換えていく方針。新規追加コードはこちらを使うこと。

use super::logging;

/// 汎用エラーメッセージを整形する。
///
/// `format!("{context}: {err}")` と等価だが、命名で意図を明示できる。
/// 重要: 戻り値は UI まで届くため、ユーザー入力値 (PII) を含めないこと。
///
/// # 引数
/// * `context` - 操作内容を表す説明文 (例: "メモの保存に失敗しました")。
/// * `err`     - 付加する元エラー値 (`rusqlite::Error` / `io::Error` 等)。
#[allow(dead_code)] // 順次置換予定。新規追加コードから呼ばれる想定。
pub fn command_err<E: std::fmt::Display>(context: &str, err: E) -> String {
    format!("{context}: {err}")
}

/// DB 操作の失敗を `[ERROR][module] context: err` 形式でログに残し、
/// UI 向けには `context` のみを返すクロージャを生成する。
///
/// 典型用途:
/// ```ignore
/// tx.execute("INSERT INTO mira_journal_entries ...", params)
///     .map_err(db_err("journal", "メモの保存に失敗しました"))?;
/// ```
///
/// L3 R3-Sec-3 準拠:
/// - 詳細 (err) はログにのみ書き出し、UI には返さない (XSS / 情報漏洩防御)。
/// - ユーザー入力値を含むメッセージを返したい場合は呼出側で `logging::redact`
///   を通してから別経路で組み立てること。
pub fn db_err<E: std::fmt::Display>(
    module: &'static str,
    context: &'static str,
) -> impl Fn(E) -> String {
    move |err: E| {
        logging::log_error(module, &format!("{context}: {err}"));
        context.to_string()
    }
}
