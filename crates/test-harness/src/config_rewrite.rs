use std::collections::BTreeMap;

use anyhow::Context;
use anyhow::Result;
use anyhow::bail;
use toml::Table;
use toml::Value;

use crate::rename::Rename;

pub fn rewrite(text: &str, renames: &BTreeMap<String, Rename>) -> Result<String> {
    rewrite_with(text, &Table::new(), renames)
}

pub fn rewrite_with(
    text: &str,
    overrides: &Table,
    renames: &BTreeMap<String, Rename>,
) -> Result<String> {
    let mut config: Table = toml::from_str(text).context("parsing the resolver config")?;
    for (key, value) in overrides {
        config.insert(key.clone(), value.clone());
    }
    for (from, rename) in renames {
        rename_field(&mut config, from, rename)?;
    }

    Ok(toml::to_string(&config)?)
}

fn rename_field(config: &mut Table, from: &str, rename: &Rename) -> Result<()> {
    let mut found = false;
    for field in tables_mut(config.get_mut("fields")) {
        if field.get("name").and_then(Value::as_str) == Some(from) {
            field.insert("name".into(), rename.to.clone().into());
            field.insert("kind".into(), rename.kind.clone().into());
            field.insert("m".into(), floats(&rename.m));
            field.insert("u".into(), floats(&rename.u));
            found = true;
        }
    }
    if !found {
        bail!("the resolver config has no field {from}");
    }

    for key in tables_mut(config.get_mut("blocking")) {
        for part in tables_mut(key.get_mut("parts")) {
            if part.get("field").and_then(Value::as_str) == Some(from) {
                part.insert("field".into(), rename.to.clone().into());
            }
        }
    }

    if let Some(Value::Array(swaps)) = config.get_mut("swaps") {
        for swap in swaps.iter_mut() {
            if let Value::Array(names) = swap {
                for name in names.iter_mut() {
                    if name.as_str() == Some(from) {
                        *name = rename.to.clone().into();
                    }
                }
            }
        }
    }

    if let Some(Value::Table(identity)) = config.get_mut("identity") {
        for section in ["agree", "conflict"] {
            if let Some(Value::Table(rule)) = identity.get_mut(section) {
                rename_rule(rule, from, rename)?;
            }
        }
        for rule in tables_mut(identity.get_mut("distinct")) {
            rename_rule(rule, from, rename)?;
        }
    }

    Ok(())
}

fn rename_rule(rule: &mut Table, from: &str, rename: &Rename) -> Result<()> {
    let Some(value) = rule.remove(from) else {
        return Ok(());
    };
    let mapped = match value {
        Value::String(level) => level_of(&level, rename)?.into(),
        Value::Array(levels) => Value::Array(
            levels
                .iter()
                .map(|level| {
                    let level = level.as_str().context("a level must be a string")?;
                    Ok(level_of(level, rename)?.into())
                })
                .collect::<Result<_>>()?,
        ),
        other => bail!("unexpected identity value {other} for {from}"),
    };
    rule.insert(rename.to.clone(), mapped);

    Ok(())
}

fn level_of(level: &str, rename: &Rename) -> Result<String> {
    rename
        .levels
        .get(level)
        .cloned()
        .with_context(|| format!("no level mapping for {level} on {}", rename.to))
}

fn tables_mut(value: Option<&mut Value>) -> impl Iterator<Item = &mut Table> {
    let items = match value {
        Some(Value::Array(items)) => items.as_mut_slice(),
        _ => &mut [],
    };

    items.iter_mut().filter_map(Value::as_table_mut)
}

fn floats(values: &[f64]) -> Value {
    Value::Array(values.iter().map(|&value| value.into()).collect())
}
