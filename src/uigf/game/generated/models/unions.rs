// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use azure_core::fmt::SafeDebug;
use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, SafeDebug, Serialize)]
#[serde(untagged)]
pub enum CharacterDetailRequestCharacterId {
    Int64(i64),
    String(String),
}
