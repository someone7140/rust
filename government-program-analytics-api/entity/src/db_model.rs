// 府省庁
#[derive(Debug, toasty::Model)]
pub struct Ministry {
    #[key]
    pub id: i64,
    #[unique]
    pub name: String,
}

// 局・庁
#[derive(Debug, toasty::Model)]
pub struct Agency {
    #[key]
    pub id: i64,
    #[unique]
    pub name: String,
}

// 部
#[derive(Debug, toasty::Model)]
pub struct Department {
    #[key]
    pub id: i64,
    #[unique]
    pub name: String,
}

// 課
#[derive(Debug, toasty::Model)]
pub struct Section {
    #[key]
    pub id: i64,
    #[unique]
    pub name: String,
}

// 室
#[derive(Debug, toasty::Model)]
pub struct Office {
    #[key]
    pub id: i64,
    #[unique]
    pub name: String,
}

// 担当者
#[derive(Debug, toasty::Model)]
pub struct PersonInCharge {
    #[key]
    pub id: i64,
    #[unique]
    pub name: String,
}

// 法令
#[derive(Debug, toasty::Model)]
pub struct Law {
    #[key]
    pub id: String,
    pub name: String,
    pub law_number: String,
    pub year: Option<i32>,
}

// 基本情報
#[derive(Debug, toasty::Model)]
pub struct Project {
    #[key]
    pub project_id: i64,
    pub project_name: String,
    pub responsible_ministry_id: i64,
    pub ministry_id: i64,
    pub agency_id: Option<i64>,
    pub department_id: Option<i64>,
    pub section_name: Option<i64>,
    pub office_name: Option<i64>,
    pub person_in_charge_id: Option<i64>,
    pub project_purpose: String,
    pub project_situation: String,
    pub project_overview: String,
    pub overview_url: Option<String>,
    pub start_year: Option<i64>,
    pub end_year: Option<i64>,
    pub policy: Option<String>,
    pub policy_measure: Option<String>,
    pub policy_url: Option<String>,
    pub law_id: Option<String>,
    pub law_article: Option<String>,
    pub law_paragraph: Option<String>,
    pub law_item: Option<String>,
    pub plan_notification_name: Option<String>,
    pub plan_notification_url: Option<String>,
    pub subsidy_target: Option<String>,
    pub subsidy_rate: Option<String>,
    pub subsidy_limit: Option<String>,
    pub subsidy_url: Option<String>,
}

// 関連事業
#[derive(Debug, toasty::Model)]
pub struct RelationProject {
    #[key]
    pub project_id: i64,
    #[key]
    pub relation_project_id: i64,
    pub relationship: String,
}

// 予算サマリー
#[derive(Debug, toasty::Model)]
pub struct BudgetSummary {
    #[key]
    pub project_id: i64,
    #[key]
    pub budget_year: i32,
    pub initial_budget: i64,
    pub supplementary_budget: i64,
    pub carried_over_budget: i64,
    pub contingency_budget: i64,
    pub summary_budget: i64,
    pub executuon_budget: i64,
    pub executuon_rate: Option<f64>,
    pub carried_forward_budget: i64,
    pub request_budget: i64,
    pub reason_for_change: Option<String>,
}

// 会計区分
#[derive(Debug, toasty::Model)]
pub struct AccountCategory {
    #[key]
    pub id: i64,
    pub name: String,
}

// 予算種別
#[derive(Debug, toasty::Model)]
pub struct BudgetCategory {
    #[key]
    pub id: i64,
    pub name: String,
}

// 予算の項
#[derive(Debug, toasty::Model)]
pub struct BudgetSection {
    #[key]
    pub id: i64,
    pub name: String,
}

// 予算の目
#[derive(Debug, toasty::Model)]
pub struct BudgetItem {
    #[key]
    pub id: i64,
    pub name: String,
}

// 予算詳細
#[derive(Debug, toasty::Model)]
pub struct BudgetDetail {
    #[key]
    pub project_id: i64,
    #[key]
    pub budget_year: i32,
    pub account_category_id: i64,
    pub budget_category_id: i64,
    pub budget_section_id: Option<i64>,
    pub budget_item_id: i64,
    pub budget_amount: i64,
    pub request_budget: Option<i64>,
    pub remarks: Option<String>,
}
