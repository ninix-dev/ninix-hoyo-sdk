// 版权所有 © Microsoft Corporation，保留所有权利。
// 本文件使用 MIT 许可证，原始声明见 NOTICE。
//
// 本文件由 Microsoft (R) Rust 代码生成器生成，请勿手动编辑。

use super::{
    CommunityTelemetryUploadRequest, H5CollectorUploadRequest, LegacyCrashReport,
    MobileDeviceSessionRequest, MobileLoginRequest, MobilePreloadConfigRequest,
    MobileStartupRequest, MobileWindowPrepareRequest, MobileWindowShowRequest,
    ZenlessFeedbackCollectionRequest,
};
use azure_core::{Result, http::RequestContent, json::to_json};

impl TryFrom<CommunityTelemetryUploadRequest> for RequestContent<CommunityTelemetryUploadRequest> {
    type Error = azure_core::Error;
    fn try_from(value: CommunityTelemetryUploadRequest) -> Result<Self> {
        Ok(to_json(&value)?.into())
    }
}

impl TryFrom<H5CollectorUploadRequest> for RequestContent<H5CollectorUploadRequest> {
    type Error = azure_core::Error;
    fn try_from(value: H5CollectorUploadRequest) -> Result<Self> {
        Ok(to_json(&value)?.into())
    }
}

impl TryFrom<LegacyCrashReport> for RequestContent<LegacyCrashReport> {
    type Error = azure_core::Error;
    fn try_from(value: LegacyCrashReport) -> Result<Self> {
        Ok(to_json(&value)?.into())
    }
}

impl TryFrom<MobileDeviceSessionRequest> for RequestContent<MobileDeviceSessionRequest> {
    type Error = azure_core::Error;
    fn try_from(value: MobileDeviceSessionRequest) -> Result<Self> {
        Ok(to_json(&value)?.into())
    }
}

impl TryFrom<MobileLoginRequest> for RequestContent<MobileLoginRequest> {
    type Error = azure_core::Error;
    fn try_from(value: MobileLoginRequest) -> Result<Self> {
        Ok(to_json(&value)?.into())
    }
}

impl TryFrom<MobilePreloadConfigRequest> for RequestContent<MobilePreloadConfigRequest> {
    type Error = azure_core::Error;
    fn try_from(value: MobilePreloadConfigRequest) -> Result<Self> {
        Ok(to_json(&value)?.into())
    }
}

impl TryFrom<MobileStartupRequest> for RequestContent<MobileStartupRequest> {
    type Error = azure_core::Error;
    fn try_from(value: MobileStartupRequest) -> Result<Self> {
        Ok(to_json(&value)?.into())
    }
}

impl TryFrom<MobileWindowPrepareRequest> for RequestContent<MobileWindowPrepareRequest> {
    type Error = azure_core::Error;
    fn try_from(value: MobileWindowPrepareRequest) -> Result<Self> {
        Ok(to_json(&value)?.into())
    }
}

impl TryFrom<MobileWindowShowRequest> for RequestContent<MobileWindowShowRequest> {
    type Error = azure_core::Error;
    fn try_from(value: MobileWindowShowRequest) -> Result<Self> {
        Ok(to_json(&value)?.into())
    }
}

impl TryFrom<ZenlessFeedbackCollectionRequest>
    for RequestContent<ZenlessFeedbackCollectionRequest>
{
    type Error = azure_core::Error;
    fn try_from(value: ZenlessFeedbackCollectionRequest) -> Result<Self> {
        Ok(to_json(&value)?.into())
    }
}
