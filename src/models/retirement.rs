use rusqlite::{Connection, params};
use serde::Serialize;
use anyhow::Context;
use crate::core::errors::DokfinError;

#[derive(Debug, Serialize)]
pub struct RetirementPlan {
    pub id: String,
    pub entity_id: Option<String>,
    pub monthly_expense: f64,
    pub current_age: i64,
    pub retire_age: i64,
    pub life_expectancy: i64,
    pub inflation: f64,
    pub expected_return: f64,
    pub corpus_needed: Option<f64>,
    pub created_at: Option<String>,
}

pub fn create(conn: &Connection, plan: &RetirementPlan) -> anyhow::Result<()> {
    let exists: bool = conn
        .query_row("SELECT COUNT(*) > 0 FROM retirement_plans WHERE id = ?1", params![plan.id], |row| row.get(0))
        .unwrap_or(false);
    if exists {
        return Err(DokfinError::AlreadyExists(format!("Retirement plan '{}' already exists", plan.id)).into());
    }
    conn.execute(
        "INSERT INTO retirement_plans (id, entity_id, monthly_expense, current_age, retire_age, life_expectancy, inflation, expected_return, corpus_needed) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            plan.id, plan.entity_id, plan.monthly_expense, plan.current_age, plan.retire_age,
            plan.life_expectancy, plan.inflation, plan.expected_return, plan.corpus_needed,
        ],
    ).context("Failed to create retirement plan")?;
    Ok(())
}

pub fn get(conn: &Connection, id: &str) -> anyhow::Result<RetirementPlan> {
    conn.query_row(
        "SELECT id, entity_id, monthly_expense, current_age, retire_age, life_expectancy, inflation, expected_return, corpus_needed, created_at \
         FROM retirement_plans WHERE id = ?1",
        params![id],
        |row| {
            Ok(RetirementPlan {
                id: row.get(0)?, entity_id: row.get(1)?, monthly_expense: row.get(2)?,
                current_age: row.get(3)?, retire_age: row.get(4)?, life_expectancy: row.get(5)?,
                inflation: row.get(6)?, expected_return: row.get(7)?,
                corpus_needed: row.get(8)?, created_at: row.get(9)?,
            })
        },
    ).map_err(|_| DokfinError::NotFound(format!("Retirement plan '{id}' not found")).into())
}

pub fn list_all(conn: &Connection) -> anyhow::Result<Vec<RetirementPlan>> {
    let mut stmt = conn.prepare(
        "SELECT id, entity_id, monthly_expense, current_age, retire_age, life_expectancy, inflation, expected_return, corpus_needed, created_at \
         FROM retirement_plans ORDER BY created_at DESC"
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(RetirementPlan {
            id: row.get(0)?, entity_id: row.get(1)?, monthly_expense: row.get(2)?,
            current_age: row.get(3)?, retire_age: row.get(4)?, life_expectancy: row.get(5)?,
            inflation: row.get(6)?, expected_return: row.get(7)?,
            corpus_needed: row.get(8)?, created_at: row.get(9)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn list_by_entity(conn: &Connection, entity_id: &str) -> anyhow::Result<Vec<RetirementPlan>> {
    let mut stmt = conn.prepare(
        "SELECT id, entity_id, monthly_expense, current_age, retire_age, life_expectancy, inflation, expected_return, corpus_needed, created_at \
         FROM retirement_plans WHERE entity_id = ?1 ORDER BY created_at DESC"
    )?;
    let rows = stmt.query_map(params![entity_id], |row| {
        Ok(RetirementPlan {
            id: row.get(0)?, entity_id: row.get(1)?, monthly_expense: row.get(2)?,
            current_age: row.get(3)?, retire_age: row.get(4)?, life_expectancy: row.get(5)?,
            inflation: row.get(6)?, expected_return: row.get(7)?,
            corpus_needed: row.get(8)?, created_at: row.get(9)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn delete(conn: &Connection, id: &str) -> anyhow::Result<()> {
    let deleted = conn.execute("DELETE FROM retirement_plans WHERE id = ?1", params![id])
        .context("Failed to delete retirement plan")?;
    if deleted == 0 {
        return Err(DokfinError::NotFound(format!("Retirement plan '{id}' not found")).into());
    }
    Ok(())
}
