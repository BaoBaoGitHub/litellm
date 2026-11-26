//! A roster entry as the auth cache holds it, in a team's roster and nested in a key's entry.

use litellm_python_compat::{Value, json};
use litellm_redis_store::{DecodeError, FromValue, auth_cache::MemberEntry};
use litellm_repositories::RawJson;

use crate::Error;

/// [`member_entry`] for a column that holds one roster entry.
pub(crate) fn member(entry: &RawJson) -> Result<MemberEntry, Error> {
    json::loads(entry.get())
        .map_err(|_| Error::row("user_id"))
        .and_then(|entry| member_entry(&entry))
}

/// The roster entry as `Member` dumps it: its three fields, whatever else the entry holds. A
/// refusal names the entry's field the model refused, and `user_id` for an entry that is no object
/// or names neither a user id nor an email, which the model refuses as a whole.
pub(crate) fn member_entry(entry: &Value) -> Result<MemberEntry, Error> {
    if !matches!(entry, Value::Dict(_)) {
        return Err(Error::row("user_id"));
    }
    let member = MemberEntry::from_value(entry).map_err(|error| match error {
        DecodeError::Shape(field) => Error::row(field),
        DecodeError::NotUtf8 | DecodeError::Unparsed(_) => Error::row("user_id"),
    })?;
    if member.user_id.is_none() && member.user_email.is_none() {
        return Err(Error::row("user_id"));
    }
    Ok(MemberEntry {
        unread: Vec::new(),
        ..member
    })
}
