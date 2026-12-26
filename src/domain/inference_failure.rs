//! Why a run's inference failed, as the session and the `--output json` envelope record it.
//!
//! A caller reads `kind` to decide what to do next; `code` and `type` are what the
//! provider said, kept for display. Only structure is read -- a status, an error code, an
//! identifier -- never the sentence beside it, so what cannot be told apart is `provider`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FailureKind {
    /// Rate limit or overload: the same request can succeed later.
    Transient,
    /// The account's allowance is used up.
    Quota,
    /// The credential was refused.
    Auth,
    /// The provider refused what was sent.
    Request,
    /// Everything else, a dropped connection included.
    #[default]
    Provider,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct InferenceFailure {
    pub kind: FailureKind,
    /// The HTTP status, or the provider's own numeric code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<u16>,
    #[serde(default, rename = "type", skip_serializing_if = "Option::is_none")]
    pub error_type: Option<String>,
}

/// Identifiers for a used-up allowance. Read before the status: OpenAI sends
/// `insufficient_quota` as a 429, which waiting does not fix.
const QUOTA_NAMES: &[&str] = &[
    "insufficient_quota",
    "billing_error",
    "usageLimitExceeded",
    "apiKeySpendLimitExceeded",
    "projectSpendLimitExceeded",
    "organizationSpendLimitExceeded",
    "sessionBudgetExceeded",
];
const AUTH_NAMES: &[&str] = &[
    "authentication_error",
    "permission_error",
    "authentication_failed",
    "oauth_org_not_allowed",
    "account_on_hold",
    "verification_required",
    "cloud_credential_error",
    "unauthorized",
];
const TRANSIENT_NAMES: &[&str] = &[
    "overloaded_error",
    "rate_limit_error",
    "rate_limit_exceeded",
    "overloaded",
    "rate_limit",
    "rateLimitExceeded",
    "serverOverloaded",
];
const REQUEST_NAMES: &[&str] = &[
    "invalid_request_error",
    "invalid_request",
    "model_not_found",
    "badRequest",
    "modelNotFound",
];

impl InferenceFailure {
    /// A failure known only by its kind.
    pub fn of_kind(kind: FailureKind) -> Self {
        Self {
            kind,
            ..Self::default()
        }
    }

    /// `names` are the identifiers the provider gave, the one to display first.
    pub fn classify<'a>(code: Option<u16>, names: impl IntoIterator<Item = &'a str>) -> Self {
        let names: Vec<&str> = names.into_iter().collect();
        let named = |list: &[&str]| names.iter().any(|name| list.contains(name));
        let kind = if code == Some(402) || named(QUOTA_NAMES) {
            FailureKind::Quota
        } else if matches!(code, Some(401 | 403)) || named(AUTH_NAMES) {
            FailureKind::Auth
        } else if matches!(code, Some(429 | 502 | 503 | 504 | 529)) || named(TRANSIENT_NAMES) {
            FailureKind::Transient
        } else if matches!(code, Some(400 | 404 | 413 | 422)) || named(REQUEST_NAMES) {
            FailureKind::Request
        } else {
            FailureKind::Provider
        };
        Self {
            kind,
            code,
            error_type: names.first().map(|name| name.to_string()),
        }
    }

    /// What `error` says about itself; `provider` when it carries no structure.
    pub fn of(error: &anyhow::Error) -> Self {
        error
            .downcast_ref::<ProviderError>()
            .map(|e| e.failure.clone())
            .unwrap_or_default()
    }
}

/// A provider's failure that still carries what its structure said. Reads as `report`.
#[derive(Debug)]
pub struct ProviderError {
    pub report: String,
    pub failure: InferenceFailure,
}

impl std::fmt::Display for ProviderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.report)
    }
}

impl std::error::Error for ProviderError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_status_or_an_identifier_decides_the_kind() {
        use FailureKind::*;
        let cases: &[(Option<u16>, &[&str], FailureKind)] = &[
            (Some(429), &[], Transient),
            (Some(502), &[], Transient),
            (Some(503), &[], Transient),
            (Some(504), &[], Transient),
            (Some(529), &[], Transient),
            (None, &["overloaded_error"], Transient),
            (None, &["rate_limit_error"], Transient),
            (Some(429), &["insufficient_quota"], Quota),
            (Some(402), &[], Quota),
            (Some(401), &[], Auth),
            (Some(403), &[], Auth),
            (Some(400), &[], Request),
            (None, &["invalid_request_error"], Request),
            (Some(500), &[], Provider),
            (None, &[], Provider),
        ];
        for (code, names, kind) in cases {
            let failure = InferenceFailure::classify(*code, names.iter().copied());
            assert_eq!(failure.kind, *kind, "{code:?} {names:?}");
        }
    }
}
