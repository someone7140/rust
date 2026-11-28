use crate::{
    model::csv_struct::{Budget21Summary, Budget22Item},
    util::{csv_util, db_util::batch_insert},
};
use entity::db_model::{
    AccountCategory, BudgetCategory, BudgetDetail, BudgetItem, BudgetSection, BudgetSummary,
};
use std::{
    collections::{HashMap, HashSet},
    error::Error,
};
use toasty::{
    Db,
    stmt::{List, Query},
};

// 予算のインポート
pub async fn import_budget(db: &mut Db) -> Result<(), Box<dyn Error>> {
    // 各csvから取り込み
    import_budget21_summary(db).await?;
    import_budget22_budget(db).await?;

    Ok(())
}

// 2-1_予算・執行_サマリのcsv取り込み
pub async fn import_budget21_summary(db: &mut Db) -> Result<(), Box<dyn Error>> {
    let folder_path = std::env::var("IMPORT_DATA_FOLDER")?;
    let budget21_summary_itr = csv_util::read_csv::<Budget21Summary>("2-1", &folder_path)?;
    let budget21_summaries = budget21_summary_itr.collect::<Result<Vec<_>, _>>()?;

    let budget_summaries: Vec<BudgetSummary> = budget21_summaries
        .into_iter()
        .filter(|row| row.initial_budget.is_some())
        .map(|row| BudgetSummary {
            project_id: row.project_id,
            budget_year: row.budget_year,
            initial_budget: row.initial_budget.map(|v| v as i64).unwrap_or(0),
            supplementary_budget: row.supplementary_budget.map(|v| v as i64).unwrap_or(0),
            carried_over_budget: row.carried_over_budget.map(|v| v as i64).unwrap_or(0),
            contingency_budget: row.contingency_budget.map(|v| v as i64).unwrap_or(0),
            summary_budget: row.summary_budget.map(|v| v as i64).unwrap_or(0),
            executuon_budget: row.executuon_budget.map(|v| v as i64).unwrap_or(0),
            executuon_rate: row.executuon_rate,
            carried_forward_budget: row.carried_forward_budget.map(|v| v as i64).unwrap_or(0),
            request_budget: row.request_budget.map(|v| v as i64).unwrap_or(0),
            reason_for_change: row.reason_for_change,
        })
        .collect();

    // 全件クリア
    Query::<List<BudgetSummary>>::all()
        .delete()
        .exec(db)
        .await?;

    // 登録
    batch_insert::<BudgetSummary, _, _>(
        db,
        &budget_summaries,
        BudgetSummary::create_many,
        |b, item| {
            item.project_id(b.project_id)
                .budget_year(b.budget_year)
                .initial_budget(b.initial_budget)
                .supplementary_budget(b.supplementary_budget)
                .carried_over_budget(b.carried_over_budget)
                .contingency_budget(b.contingency_budget)
                .summary_budget(b.summary_budget)
                .executuon_budget(b.executuon_budget)
                .executuon_rate(b.executuon_rate)
                .carried_forward_budget(b.carried_forward_budget)
                .request_budget(b.request_budget)
                .reason_for_change(b.reason_for_change.clone())
        },
    )
    .await?;

    Ok(())
}

// 2-2_予算・執行_予算種別・歳出予算項目のcsvの取り込み
pub async fn import_budget22_budget(db: &mut Db) -> Result<(), Box<dyn Error>> {
    let folder_path = std::env::var("IMPORT_DATA_FOLDER")?;
    let budget22_item_itr = csv_util::read_csv::<Budget22Item>("2-2", &folder_path)?;
    let budget22_items = budget22_item_itr.collect::<Result<Vec<_>, _>>()?;

    // 会計区分
    let mut account_category_names = Vec::new();
    let mut account_category_name_set = HashSet::new();
    // 予算種別
    let mut budget_category_names = Vec::new();
    let mut budget_category_name_set = HashSet::new();
    // 項
    let mut budget_section_names = Vec::new();
    let mut budget_section_name_set = HashSet::new();
    // 目
    let mut budget_item_names = Vec::new();
    let mut budget_item_name_set = HashSet::new();

    for row in &budget22_items {
        if !row.account_category.is_empty()
            && account_category_name_set.insert(row.account_category.clone())
        {
            account_category_names.push(row.account_category.clone());
        }
        if !row.budget_category.is_empty()
            && budget_category_name_set.insert(row.budget_category.clone())
        {
            budget_category_names.push(row.budget_category.clone());
        }
        if let Some(budget_section) = &row.budget_section {
            if !budget_section.is_empty() && budget_section_name_set.insert(budget_section.clone())
            {
                budget_section_names.push(budget_section.clone());
            }
        }
        if let Some(budget_item) = &row.budget_item {
            if !budget_item.is_empty() && budget_item_name_set.insert(budget_item.clone()) {
                budget_item_names.push(budget_item.clone());
            }
        }

        if let Some(additional_info) = &row.additional_info {
            let parts = additional_info
                .split('　')
                .map(str::trim)
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>();

            match parts.as_slice() {
                [section, item] => {
                    if budget_section_name_set.insert((*section).to_owned()) {
                        budget_section_names.push((*section).to_owned());
                    }
                    if budget_item_name_set.insert((*item).to_owned()) {
                        budget_item_names.push((*item).to_owned());
                    }
                }
                [item] => {
                    if budget_item_name_set.insert((*item).to_owned()) {
                        budget_item_names.push((*item).to_owned());
                    }
                }
                _ => {}
            }
        }
    }

    let account_categories: Vec<(i64, String)> = account_category_names
        .into_iter()
        .enumerate()
        .map(|(index, name)| ((index + 1) as i64, name))
        .collect();
    let budget_categories: Vec<(i64, String)> = budget_category_names
        .into_iter()
        .enumerate()
        .map(|(index, name)| ((index + 1) as i64, name))
        .collect();
    let budget_sections: Vec<(i64, String)> = budget_section_names
        .into_iter()
        .enumerate()
        .map(|(index, name)| ((index + 1) as i64, name))
        .collect();
    let budget_items: Vec<(i64, String)> = budget_item_names
        .into_iter()
        .enumerate()
        .map(|(index, name)| ((index + 1) as i64, name))
        .collect();

    Query::<List<AccountCategory>>::all()
        .delete()
        .exec(db)
        .await?;
    batch_insert::<AccountCategory, _, _>(
        db,
        &account_categories,
        AccountCategory::create_many,
        |(id, name), item| item.id(*id).name(name.clone()),
    )
    .await?;

    Query::<List<BudgetCategory>>::all()
        .delete()
        .exec(db)
        .await?;
    batch_insert::<BudgetCategory, _, _>(
        db,
        &budget_categories,
        BudgetCategory::create_many,
        |(id, name), item| item.id(*id).name(name.clone()),
    )
    .await?;

    Query::<List<BudgetSection>>::all()
        .delete()
        .exec(db)
        .await?;
    batch_insert::<BudgetSection, _, _>(
        db,
        &budget_sections,
        BudgetSection::create_many,
        |(id, name), item| item.id(*id).name(name.clone()),
    )
    .await?;

    Query::<List<BudgetItem>>::all().delete().exec(db).await?;
    batch_insert::<BudgetItem, _, _>(
        db,
        &budget_items,
        BudgetItem::create_many,
        |(id, name), item| item.id(*id).name(name.clone()),
    )
    .await?;

    let account_category_map: HashMap<String, i64> = account_categories
        .iter()
        .map(|(id, name)| (name.clone(), *id))
        .collect();
    let budget_category_map: HashMap<String, i64> = budget_categories
        .iter()
        .map(|(id, name)| (name.clone(), *id))
        .collect();
    let budget_section_map: HashMap<String, i64> = budget_sections
        .iter()
        .map(|(id, name)| (name.clone(), *id))
        .collect();
    let budget_item_map: HashMap<String, i64> = budget_items
        .iter()
        .map(|(id, name)| (name.clone(), *id))
        .collect();

    let mut budget_details = Vec::new();
    for row in &budget22_items {
        let (section_name, item_name) = if row
            .budget_section
            .as_deref()
            .filter(|s| !s.is_empty())
            .is_some()
            || row
                .budget_item
                .as_deref()
                .filter(|s| !s.is_empty())
                .is_some()
        {
            (
                row.budget_section.clone().filter(|s| !s.is_empty()),
                row.budget_item.clone().filter(|s| !s.is_empty()),
            )
        } else if let Some(additional_info) =
            row.additional_info.as_deref().filter(|s| !s.is_empty())
        {
            let parts = additional_info
                .split('　')
                .map(str::trim)
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>();

            match parts.as_slice() {
                [section, item] => (Some((*section).to_owned()), Some((*item).to_owned())),
                [item] => (None, Some((*item).to_owned())),
                _ => (None, None),
            }
        } else {
            (None, None)
        };

        let Some(account_category_id) = account_category_map.get(&row.account_category).copied()
        else {
            continue;
        };
        let Some(budget_category_id) = budget_category_map.get(&row.budget_category).copied()
        else {
            continue;
        };
        let Some(item_name) = item_name else {
            continue;
        };
        let Some(budget_item_id) = budget_item_map.get(&item_name).copied() else {
            continue;
        };
        let budget_section_id = section_name
            .as_ref()
            .and_then(|name| budget_section_map.get(name).copied());

        budget_details.push(BudgetDetail {
            project_id: row.project_id,
            budget_year: row.budget_year,
            account_category_id,
            budget_category_id,
            budget_section_id,
            budget_item_id,
            budget_amount: row.budget_amount,
            request_budget: row.request_budget.map(|v| v as i64),
            remarks: row.remarks.clone(),
        });
    }

    Query::<List<BudgetDetail>>::all()
        .delete()
        .exec(db)
        .await?;
    batch_insert::<BudgetDetail, _, _>(
        db,
        &budget_details,
        BudgetDetail::create_many,
        |b, item| {
            item.project_id(b.project_id)
                .budget_year(b.budget_year)
                .account_category_id(b.account_category_id)
                .budget_category_id(b.budget_category_id)
                .budget_section_id(b.budget_section_id)
                .budget_item_id(b.budget_item_id)
                .budget_amount(b.budget_amount)
                .request_budget(b.request_budget)
                .remarks(b.remarks.clone())
        },
    )
    .await?;

    Ok(())
}
