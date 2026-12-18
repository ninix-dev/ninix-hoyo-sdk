// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use super::ListRequestAction;
use azure_core::error::{Error, ErrorKind};
use std::{
    convert::AsRef,
    fmt::{Display, Formatter},
    str::FromStr,
};

impl FromStr for ListRequestAction {
    type Err = Error;
    fn from_str(s: &str) -> ::core::result::Result<Self, <Self as FromStr>::Err> {
        Ok(match s {
            "1" => ListRequestAction::INVLD_IDENTIFIER_1,
            "2" => ListRequestAction::INVLD_IDENTIFIER_2,
            _ => {
                return Err(Error::with_message_fn(ErrorKind::DataConversion, || {
                    format!("unknown variant of ListRequestAction found: \"{s}\"")
                }));
            }
        })
    }
}

impl AsRef<str> for ListRequestAction {
    fn as_ref(&self) -> &str {
        match self {
            ListRequestAction::INVLD_IDENTIFIER_1 => "1",
            ListRequestAction::INVLD_IDENTIFIER_2 => "2",
        }
    }
}

impl Display for ListRequestAction {
    fn fmt(&self, f: &mut Formatter<'_>) -> ::std::fmt::Result {
        match self {
            ListRequestAction::INVLD_IDENTIFIER_1 => Display::fmt("1", f),
            ListRequestAction::INVLD_IDENTIFIER_2 => Display::fmt("2", f),
        }
    }
}
