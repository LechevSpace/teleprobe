use core::fmt;
use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::api::DebugProbeSelectorShim;

fn default_default_timeout() -> u64 {
    10
}
fn default_max_timeout() -> u64 {
    60
}

#[derive(Clone, Debug, Deserialize)]
pub struct Config {
    pub targets: Vec<Target>,
    pub auths: Vec<Auth>,
    /// In seconds, per job
    #[serde(default = "default_default_timeout")]
    pub default_timeout: u64,
    /// In seconds, per job
    #[serde(default = "default_max_timeout")]
    pub max_timeout: u64,
}

#[derive(Clone, Deserialize)]
pub enum Auth {
    #[serde(rename = "oidc")]
    Oidc(OidcAuth),
    #[serde(rename = "token")]
    Token(TokenAuth),
}
impl fmt::Debug for Auth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Oidc(_arg0) => f.debug_tuple("Oidc").field(&"SENSITIVE").finish(),
            Self::Token(_arg0) => f.debug_tuple("Token").field(&"SENSITIVE").finish(),
        }
    }
}

impl ToString for Auth {
    fn to_string(&self) -> String {
        match self {
            Auth::Oidc(_) => "OIDC",
            Auth::Token(_) => "Token",
        }
        .to_string()
    }
}

#[derive(Clone, Deserialize)]
pub struct OidcAuth {
    pub issuer: String,
    pub rules: Vec<OidcAuthRule>,
}

#[derive(Clone, Deserialize)]
pub struct OidcAuthRule {
    #[serde(default)]
    pub claims: HashMap<String, String>,
}

#[derive(Clone, Deserialize)]
pub struct TokenAuth {
    pub token: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Target {
    pub name: String,
    pub chip: String,
    pub probe: DebugProbeSelectorShim,
    #[serde(default)]
    pub connect_under_reset: bool,
    #[serde(default)]
    pub speed: Option<u32>,
    #[serde(default)]
    pub power_reset: bool,
    #[serde(default = "default_cycle_delay_seconds")]
    pub cycle_delay_seconds: f64,
    #[serde(default = "default_max_settle_time_millis")]
    pub max_settle_time_millis: u64,
}

fn default_cycle_delay_seconds() -> f64 {
    0.5
}

fn default_max_settle_time_millis() -> u64 {
    60000
}

#[derive(Clone, Serialize, Deserialize)]
pub struct TargetList {
    pub targets: Vec<Target>,
}
