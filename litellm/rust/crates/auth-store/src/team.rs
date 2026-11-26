//! A team as the database holds it, in the shape the auth cache holds it.

use std::sync::Arc;

use litellm_python_compat::{Value, json};
use litellm_redis_store::auth_cache::{MemberEntry, TeamEntry};
use litellm_repositories::{RawJson, Side, Team, TeamRepository};

use crate::{
    Error,
    column::{nullable, nullable_list_or_text, nullable_or_text, time},
    error::within,
    member::member_entry,
};

/// The team as the database holds it, in the shape the auth cache holds it: the row with its
/// model alias table, and nothing else nested.
pub struct TeamDatabase {
    teams: Arc<TeamRepository>,
}

impl TeamDatabase {
    pub fn new(teams: Arc<TeamRepository>) -> Self {
        Self { teams }
    }

    /// The team `team_id`, or `None` when no row has that id. The object permission the team
    /// points at is not read, and `last_refreshed_at` is unset, since the host that caches the
    /// team stamps it.
    pub async fn team(&self, team_id: &str, side: Side) -> Result<Option<TeamEntry>, Error> {
        self.teams
            .find_with_model_aliases(team_id, side)
            .await?
            .map(team_entry)
            .transpose()
    }
}

/// The roster as the model reads it, each entry what `Member` dumps. The column's default is
/// an empty object, which the model reads as no members.
fn roster(raw: &RawJson) -> Result<Vec<MemberEntry>, Error> {
    match json::loads(raw.get()) {
        Ok(Value::List(entries)) => entries
            .iter()
            .map(member_entry)
            .collect::<Result<_, _>>()
            .map_err(within("members_with_roles")),
        Ok(Value::Dict(fields)) if fields.is_empty() => Ok(Vec::new()),
        _ => Err(Error::row("members_with_roles")),
    }
}

/// What `LiteLLM_TeamTableCachedObj.model_dump(mode="json")` holds for `team`, or the column
/// the model would refuse the row for.
fn team_entry(team: Team) -> Result<TeamEntry, Error> {
    let Team {
        team_id,
        team_alias,
        organization_id,
        admins,
        members,
        members_with_roles,
        metadata,
        max_budget,
        soft_budget,
        spend,
        models,
        max_parallel_requests,
        tpm_limit,
        rpm_limit,
        tpd_limit,
        budget_duration,
        budget_reset_at,
        blocked,
        created_at,
        updated_at,
        model_spend,
        model_max_budget,
        router_settings,
        team_member_permissions,
        access_group_ids,
        policies,
        default_team_member_models,
        budget_limits,
        model_id,
        allow_team_guardrail_config,
        object_permission_id,
        litellm_model_table,
    } = team;
    Ok(TeamEntry {
        team_alias,
        team_id,
        organization_id,
        admins,
        members,
        members_with_roles: roster(&members_with_roles)?,
        team_member_permissions: Some(team_member_permissions),
        metadata: nullable_or_text("metadata", Some(&metadata))?,
        tpm_limit,
        rpm_limit,
        tpd_limit,
        max_budget,
        soft_budget,
        budget_duration,
        budget_limits: nullable_list_or_text("budget_limits", budget_limits.as_ref())?,
        models,
        blocked,
        router_settings: nullable_or_text("router_settings", router_settings.as_ref())?,
        access_group_ids: Some(access_group_ids),
        default_team_member_models: Some(default_team_member_models),
        spend: Some(spend),
        max_parallel_requests: max_parallel_requests.map(i64::from),
        budget_reset_at: time("budget_reset_at", budget_reset_at)?,
        model_id: model_id.map(i64::from),
        model_spend: nullable("model_spend", Some(&model_spend))?,
        model_max_budget: nullable_or_text("model_max_budget", Some(&model_max_budget))?,
        policies: Some(policies),
        allow_team_guardrail_config: Some(allow_team_guardrail_config),
        litellm_model_table: nullable("litellm_model_table", litellm_model_table.as_ref())?,
        object_permission: None,
        object_permission_id,
        updated_at: time("updated_at", Some(updated_at))?,
        created_at: time("created_at", Some(created_at))?,
        last_refreshed_at: None,
        unread: Vec::new(),
    })
}
