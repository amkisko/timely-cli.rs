//! Collect accounts plus first-account clients/projects into a local JSON snapshot.

use serde_json::{Value, json};
use timely_lib::Api;
use timely_lib::api_http::parse_account_id;
use timely_lib::api_templates_runtime;
use timely_lib::util::now_rfc3339;

use crate::export_io;

pub async fn run_export(api: &Api, file: Option<String>) -> anyhow::Result<()> {
    let snapshot = build_snapshot(api).await?;
    export_io::write_json_output(&snapshot, file.as_deref())?;
    Ok(())
}

async fn build_snapshot(api: &Api) -> anyhow::Result<Value> {
    let mut errors = Vec::new();

    let accounts = match api.send("GET", "/1.1/accounts", Vec::new(), None).await {
        Ok(value) => Some(value),
        Err(error) => {
            errors.push(format!("accounts: {error}"));
            None
        }
    };

    let (clients, projects) = match accounts
        .as_ref()
        .and_then(|value| parse_account_id(value).ok())
    {
        Some(account_id) => {
            let args = json!({ "account_id": account_id });
            let clients = match api_templates_runtime::call(api, "timely_list_clients", &args).await
            {
                Ok(value) => Some(value),
                Err(error) => {
                    errors.push(format!("clients: {error}"));
                    None
                }
            };
            let projects =
                match api_templates_runtime::call(api, "timely_list_projects", &args).await {
                    Ok(value) => Some(value),
                    Err(error) => {
                        errors.push(format!("projects: {error}"));
                        None
                    }
                };
            (clients, projects)
        }
        None => {
            if accounts.is_some() {
                errors.push("clients/projects: no account id in accounts response".to_string());
            }
            (None, None)
        }
    };

    Ok(json!({
        "exported_at": now_rfc3339(),
        "tool": "timely",
        "version": env!("CARGO_PKG_VERSION"),
        "data": {
            "accounts": accounts,
            "clients": clients,
            "projects": projects,
        },
        "errors": errors,
    }))
}
