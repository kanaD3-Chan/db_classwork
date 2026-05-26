use crate::models::*;
use dotenvy::dotenv;

use sqlx::MySqlPool;

pub async fn create_pool() -> Result<MySqlPool, sqlx::Error> {
    dotenv().unwrap();
    let database_url = dotenvy::var("DATABASE_URL").unwrap();
    let pool = MySqlPool::connect(&database_url).await?;

    sqlx::query("SELECT 1;").execute(&pool).await?;
    println!("Database connected success.");
    Ok(pool)
}

pub async fn query_all_packages(pool: &MySqlPool) -> Result<Vec<Package>, sqlx::Error> {
    let packages = sqlx::query_as::<_, Package>("SELECT * FROM packages ORDER BY package_id")
        .fetch_all(pool)
        .await?;

    Ok(packages)
}

pub async fn register_package(
    pool: &MySqlPool,
    tracking_no: &str,
    recipient_name: &str,
    recipient_phone: &str,
    shelf_id: i32,
    courier_company: &str,
    pickup_code: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO packages (tracking_no, recipient_name,
recipient_phone, shelf_id, courier_company, status, arrival_time, pickup_code)
VALUES (?, ?, ?, ?, ?, 'pending', NOW(), ?)",
    )
    .bind(tracking_no)
    .bind(recipient_name)
    .bind(recipient_phone)
    .bind(shelf_id)
    .bind(courier_company)
    .bind(pickup_code)
    .execute(pool)
    .await?;

    sqlx::query("UPDATE shelves SET current_count = current_count + 1 WHERE shelf_id = ?")
        .bind(shelf_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn pickup_package(
    pool: &MySqlPool,
    tracking_no: &str,
) -> Result<Option<Package>, sqlx::Error> {
    let package = sqlx::query_as::<_, Package>("SELECT * FROM packages WHERE tracking_no = ?")
        .bind(tracking_no)
        .fetch_optional(pool)
        .await?;

    if let Some(pkg) = package {
        if pkg.status != "pending" && pkg.status != "overdue" {
            return Ok(None);
        }

        sqlx::query(
            "UPDATE packages SET status = 'picked', pickup_time = NOW() WHERE tracking_no = ?",
        )
        .bind(tracking_no)
        .execute(pool)
        .await?;

        let shelf_id = pkg.shelf_id;
        sqlx::query("UPDATE shelves SET current_count = current_count - 1 WHERE shelf_id = ?")
            .bind(shelf_id)
            .execute(pool)
            .await?;

        let updated = sqlx::query_as::<_, Package>("SELECT * FROM packages WHERE tracking_no = ?")
            .bind(tracking_no)
            .fetch_one(pool)
            .await?;

        Ok(Some(updated))
    } else {
        Ok(None)
    }
}

pub async fn search_packages(pool: &MySqlPool, keyword: &str) -> Result<Vec<Package>, sqlx::Error> {
    let pattern = format!("%{keyword}%");
    let packages = sqlx::query_as::<_, Package>("SELECT * FROM packages WHERE recipient_name LIKE ? OR tracking_no LIKE ? ORDER BY package_id")
        .bind(&pattern)
        .bind(&pattern)
        .fetch_all(pool)
    .await?;
    Ok(packages)
}

pub async fn shelf_stats(pool: &MySqlPool) -> Result<Vec<ShelfStat>, sqlx::Error> {
    let shelves = sqlx::query_as::<_, Shelf>("SELECT * FROM shelves ORDER BY shelf_id")
        .fetch_all(pool)
        .await?;

    let mut stats = Vec::new();
    for s in shelves {
        let remaining = s.capacity - s.current_count;
        let usage_rate = if s.capacity > 0 {
            (s.current_count as f64 / s.capacity as f64) * 100.0
        } else {
            0.0
        };

        stats.push(ShelfStat {
            shelf_id: s.shelf_id,
            shelf_code: s.shelf_code,
            area: s.area,
            capacity: s.capacity,
            current_count: s.current_count,
            remaining,
            usage_rate,
        });
    }
    Ok(stats)
}

// ===== 超期包裹 =====

pub async fn overdue_packages(pool: &MySqlPool) -> Result<Vec<Package>, sqlx::Error> {
    let packages = sqlx::query_as::<_, Package>(
        "SELECT * FROM packages WHERE status = 'pending' AND DATEDIFF(NOW(), arrival_time) > 3 ORDER BY arrival_time",
    )
    .fetch_all(pool)
    .await?;
    Ok(packages)
}

pub async fn mark_overdue(pool: &MySqlPool, package_ids: &[i32]) -> Result<u64, sqlx::Error> {
    if package_ids.is_empty() {
        return Ok(0);
    }
    let placeholders: Vec<String> = package_ids.iter().map(|_| "?".to_string()).collect();
    let sql = format!(
        "UPDATE packages SET status = 'overdue' WHERE package_id IN ({})",
        placeholders.join(",")
    );
    let mut q = sqlx::query(&sql);
    for id in package_ids {
        q = q.bind(id);
    }
    let result = q.execute(pool).await?;
    Ok(result.rows_affected())
}

// ===== 投诉管理 =====

pub async fn register_complaint(
    pool: &MySqlPool,
    package_id: i32,
    complaint_type: &str,
    description: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO complaints (package_id, complaint_type, description) VALUES (?, ?, ?)",
    )
    .bind(package_id)
    .bind(complaint_type)
    .bind(description)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn query_all_complaints(pool: &MySqlPool) -> Result<Vec<Complaint>, sqlx::Error> {
    let complaints = sqlx::query_as::<_, Complaint>(
        "SELECT * FROM complaints ORDER BY created_at DESC",
    )
    .fetch_all(pool)
    .await?;
    Ok(complaints)
}

pub async fn sync_shelf_counts(pool: &MySqlPool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE shelves s SET current_count = (
	SELECT COUNT(*) FROM packages p WHERE p.shelf_id = s.shelf_id AND p.status IN ('pending', 'overdue') )",
    )
    .execute(pool)
    .await?;
    Ok(())
}

// ===== 第11讲：多表联查 =====

// 任务1：查询带快递员信息的包裹列表
pub async fn get_packages_with_courier(
    pool: &MySqlPool,
) -> Result<Vec<PackageWithCourier>, sqlx::Error> {
    let rows = sqlx::query_as::<_, PackageWithCourier>(
        "SELECT p.tracking_no, p.recipient_name, c.courier_name, c.phone
         FROM packages p
         INNER JOIN couriers c ON p.courier_id = c.courier_id
         ORDER BY p.tracking_no",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

// 任务2：查询某区域所有在职快递员
pub async fn get_active_couriers_by_area(
    pool: &MySqlPool,
    area: &str,
) -> Result<Vec<Courier>, sqlx::Error> {
    let rows = sqlx::query_as::<_, Courier>(
        "SELECT * FROM couriers WHERE area = ? AND status = 'active' ORDER BY courier_id",
    )
    .bind(area)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

// 任务3：查询投诉详情（包含快递员和包裹信息）
pub async fn get_complaints_with_details(
    pool: &MySqlPool,
) -> Result<Vec<ComplaintDetail>, sqlx::Error> {
    let rows = sqlx::query_as::<_, ComplaintDetail>(
        "SELECT cm.complaint_id, cm.complaint_type, cm.description,
                p.tracking_no, p.recipient_name,
                c.courier_name, c.phone AS courier_phone
         FROM complaints cm
         INNER JOIN packages p ON cm.package_id = p.package_id
         INNER JOIN couriers c ON p.courier_id = c.courier_id
         ORDER BY cm.complaint_id",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

// 任务4：查询空闲货架
pub async fn get_empty_shelves(pool: &MySqlPool) -> Result<Vec<Shelf>, sqlx::Error> {
    let rows = sqlx::query_as::<_, Shelf>(
        "SELECT s.* FROM shelves s
         LEFT JOIN packages p ON s.shelf_id = p.shelf_id
         WHERE p.package_id IS NULL
         ORDER BY s.shelf_id",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}
