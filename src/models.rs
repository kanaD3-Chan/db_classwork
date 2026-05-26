use chrono::NaiveDateTime;
use sqlx::FromRow;

#[derive(Debug, FromRow)]
pub struct Shelf {
    pub shelf_id: i32,
    pub shelf_code: String,
    pub area: String,
    pub capacity: i32,
    pub current_count: i32,
}

#[derive(Debug, FromRow)]
pub struct Package {
    pub package_id: i32,
    pub tracking_no: String,
    pub recipient_name: String,
    pub recipient_phone: String,
    pub courier_id: Option<i32>,
    pub shelf_id: i32,
    pub courier_company: String,
    pub status: String,
    pub arrival_time: NaiveDateTime,
    pub pickup_time: Option<NaiveDateTime>,
    pub pickup_code: String,
}

#[derive(Debug, FromRow)]
pub struct Courier {
    pub courier_id: i32,
    pub courier_name: String,
    pub phone: String,
    pub company: String,
    pub area: String,
    pub hire_date: chrono::NaiveDate,
    pub status: String,
}

#[derive(Debug, FromRow)]
pub struct Complaint {
    pub complaint_id: i32,
    pub package_id: i32,
    pub complaint_type: String,
    pub description: Option<String>,
    pub status: String,
    pub created_at: NaiveDateTime,
}

// Package with courier info (for INNER JOIN query)
#[derive(Debug, FromRow)]
pub struct PackageWithCourier {
    pub tracking_no: String,
    pub recipient_name: String,
    pub courier_name: String,
    pub phone: String,
}

// Complaint with courier and package info (for three-table JOIN)
#[derive(Debug, FromRow)]
pub struct ComplaintDetail {
    pub complaint_id: i32,
    pub complaint_type: String,
    pub description: Option<String>,
    pub tracking_no: String,
    pub recipient_name: String,
    pub courier_name: String,
    pub courier_phone: String,
}

// 用于货架统计的视图
#[derive(Debug)]
pub struct ShelfStat {
    pub shelf_id: i32,
    pub shelf_code: String,
    pub area: String,
    pub capacity: i32,
    pub current_count: i32,
    pub remaining: i32,
    pub usage_rate: f64,
}
