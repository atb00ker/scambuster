//! Environment parsing.
//!
//! Parsing takes an [`Env`] map rather than reading the process environment directly so tests
//! can pass fixed values. Every invalid or missing variable is collected before failing, and the
//! error message is a dotted key followed by the variable names.

use std::collections::HashMap;
use std::str::FromStr;

/// A snapshot of environment variables. Blank values count as unset.
#[derive(Clone, Debug, Default)]
pub struct Env(HashMap<String, String>);

impl Env {
    /// Reads the process environment.
    pub fn load() -> Self {
        std::env::vars().collect()
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        self.0
            .get(name)
            .map(|value| value.trim())
            .filter(|value| !value.is_empty())
    }
}

impl FromIterator<(String, String)> for Env {
    fn from_iter<I: IntoIterator<Item = (String, String)>>(iter: I) -> Self {
        Self(iter.into_iter().collect())
    }
}

#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
#[error("{key} {}", fields.join(", "))]
pub struct EnvError {
    pub key: &'static str,
    pub fields: Vec<&'static str>,
}

/// Collects values and the names of variables that are missing or invalid.
#[derive(Debug)]
pub struct EnvParser<'a> {
    env: &'a Env,
    invalid: Vec<&'static str>,
}

impl<'a> EnvParser<'a> {
    pub fn new(env: &'a Env) -> Self {
        Self {
            env,
            invalid: Vec::new(),
        }
    }

    pub fn optional(&self, name: &'static str) -> Option<String> {
        self.env.get(name).map(str::to_owned)
    }

    /// A required value parsed with `FromStr`.
    pub fn parse<T: FromStr + Default>(&mut self, name: &'static str) -> T {
        match self.env.get(name).map(str::parse) {
            Some(Ok(value)) => value,
            _ => {
                self.reject(name);
                T::default()
            }
        }
    }

    /// An optional value parsed with `FromStr`, falling back to `default` when unset.
    pub fn parse_or<T: FromStr>(&mut self, name: &'static str, default: T) -> T {
        match self.env.get(name).map(str::parse) {
            None => default,
            Some(Ok(value)) => value,
            Some(Err(_)) => {
                self.reject(name);
                default
            }
        }
    }

    /// Records a variable as invalid for a rule checked by the caller.
    pub fn reject(&mut self, name: &'static str) {
        if !self.invalid.contains(&name) {
            self.invalid.push(name);
        }
    }

    /// Fails with `key` and every invalid variable name, if any.
    pub fn finish(self, key: &'static str) -> Result<(), EnvError> {
        if self.invalid.is_empty() {
            Ok(())
        } else {
            Err(EnvError {
                key,
                fields: self.invalid,
            })
        }
    }
}
