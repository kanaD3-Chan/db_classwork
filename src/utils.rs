use sqlx::MySqlPool;
use std::io::{self, Write};

use crate::models::Package;
use crate::sqls::*;

pub async fn query_all_packages_cmd(pool: &MySqlPool) -> Result<(), sqlx::Error> {
    let packages: Vec<Package> = query_all_packages(pool).await?;
    println!("\n{}", "=".repeat(70));
    println!("  📦 所有包裹（共 {} 条）", packages.len());
    println!("{}", "=".repeat(70));
    println!(
        "{:<6} {:<18} {:<8} {:<10} {:<8} {:<8}",
        "编号", "快递单号", "收件人", "快递公司", "状态", "取件码"
    );
    println!("{}", "-".repeat(70));
    for p in packages {
        println!(
            "{:<6} {:<18} {:<8} {:<10} {:<8} {:<8}",
            p.package_id,
            p.tracking_no,
            p.recipient_name,
            p.courier_company,
            p.status,
            p.pickup_code,
        );
    }
    Ok(())
}

pub async fn register_package_cmd(pool: &MySqlPool) -> Result<(), sqlx::Error> {
    println!("\n📥 包裹入库——请输入以下信息：");

    print!("  快递单号：");
    io::stdout().flush()?;
    let mut tracking_no = String::new();
    io::stdin().read_line(&mut tracking_no)?;
    let tracking_no = tracking_no.trim();
    if tracking_no.is_empty() {
        println!("⚠️ 快递单号不能为空。");
        return Ok(());
    }

    print!("  收件人姓名：");
    io::stdout().flush()?;
    let mut recipient_name = String::new();
    io::stdin().read_line(&mut recipient_name)?;
    let recipient_name = recipient_name.trim();
    if recipient_name.is_empty() {
        println!("⚠️ 姓名不能为空。");
        return Ok(());
    }

    print!("  收件人手机号：");
    io::stdout().flush()?;
    let mut phone = String::new();
    io::stdin().read_line(&mut phone)?;
    let phone = phone.trim();
    if phone.is_empty() {
        println!("⚠️ 手机号不能为空。");
        return Ok(());
    }

    print!("  放在几号货架（编号数字）：");
    io::stdout().flush()?;
    let mut shelf_id_str = String::new();
    io::stdin().read_line(&mut shelf_id_str)?;
    let shelf_id: i32 = match shelf_id_str.trim().parse() {
        Ok(id) => id,
        Err(_) => {
            println!("⚠️ 货架编号必须为数字。");
            return Ok(());
        }
    };

    print!("  快递公司：");
    io::stdout().flush()?;
    let mut company = String::new();
    io::stdin().read_line(&mut company)?;
    let company = company.trim();
    if company.is_empty() {
        println!("⚠️ 快递公司不能为空。");
        return Ok(());
    }

    print!("  取件码（6位数字）：");
    io::stdout().flush()?;
    let mut code = String::new();
    io::stdin().read_line(&mut code)?;
    let code = code.trim();
    if code.is_empty() {
        println!("⚠️ 取件码不能为空。");
        return Ok(());
    }

    // 确认
    println!("\n  --- 确认入库信息 ---");
    println!("  快递单号：{}", tracking_no);
    println!("  收件人：{}", recipient_name);
    println!("  手机号：{}", phone);
    println!("  货架编号：{}", shelf_id);
    println!("  快递公司：{}", company);
    println!("  取件码：{}", code);
    print!("  确认入库？(y/n)：");
    io::stdout().flush()?;
    let mut confirm = String::new();
    io::stdin().read_line(&mut confirm)?;
    if confirm.trim().to_lowercase() != "y" {
        println!("  已取消入库。");
        return Ok(());
    }

    register_package(
        pool,
        tracking_no,
        recipient_name,
        phone,
        shelf_id,
        company,
        code,
    )
    .await?;
    println!("\n  ✅ 入库成功！包裹 {} 已登记。", tracking_no);
    Ok(())
}

pub async fn pickup_package_cmd(pool: &MySqlPool) -> Result<(), sqlx::Error> {
    print!("\n请输入要取件的快递单号：");
    io::stdout().flush()?;
    let mut tracking_no = String::new();
    io::stdin().read_line(&mut tracking_no)?;
    let tracking_no = tracking_no.trim();
    if tracking_no.is_empty() {
        println!("⚠️ 快递单号不能为空。");
        return Ok(());
    }

    let package = sqlx::query_as::<_, Package>(
        "SELECT * FROM packages WHERE tracking_no = ?",
    )
    .bind(tracking_no)
    .fetch_optional(pool)
    .await?;

    let pkg = match package {
        Some(p) => p,
        None => {
            println!("\n⚠️ 未找到单号为 {} 的包裹。", tracking_no);
            return Ok(());
        }
    };

    if pkg.status != "pending" && pkg.status != "overdue" {
        println!("\n⚠️ 包裹状态为「{}」，无法取件。", pkg.status);
        return Ok(());
    }

    println!(
        "\n  快递单号：{}\n  收件人：{}\n  快递公司：{}\n  状态：{}",
        pkg.tracking_no, pkg.recipient_name, pkg.courier_company, pkg.status
    );

    print!("  请输入取件码：");
    io::stdout().flush()?;
    let mut code = String::new();
    io::stdin().read_line(&mut code)?;
    let code = code.trim();

    if code != pkg.pickup_code {
        println!("\n⚠️ 取件码错误。");
        return Ok(());
    }

    match pickup_package(pool, tracking_no).await? {
        Some(pkg) => {
            println!(
                "\n  ✅ 取件成功！{} 的包裹 {} 已取走。",
                pkg.recipient_name, pkg.tracking_no
            );
        }
        None => {
            println!("\n⚠️ 取件失败，请重试。");
        }
    }
    Ok(())
}

pub async fn search_package_cmd(pool: &MySqlPool) -> Result<(), sqlx::Error> {
    print!("\n请输入搜索关键词（收件人姓名或快递单号）：");
    io::stdout().flush()?;
    let mut keyword = String::new();
    io::stdin().read_line(&mut keyword)?;
    let keyword = keyword.trim();
    if keyword.is_empty() {
        println!("⚠️ 关键词不能为空。");
        return Ok(());
    }

    let results: Vec<Package> = search_packages(pool, keyword).await?;
    if results.is_empty() {
        println!("\n未找到包含「{}」的包裹。", keyword);
    } else {
        println!("\n🔍 搜索「{}」找到 {} 条结果：", keyword, results.len());
        println!(
            "{:<4} {:<14} {:<8} {:<6} {:<6} {:<5}",
            "编号", "快递单号", "收件人", "快递公司", "状态", "取件码"
        );
        println!("{}", "-".repeat(70));
        for p in results {
            println!(
                "{:<6} {:<18} {:<8} {:<10} {:<8} {:<8}",
                p.package_id,
                p.tracking_no,
                p.recipient_name,
                p.courier_company,
                p.status,
                p.pickup_code
            );
        }
    }
    Ok(())
}

pub async fn shelf_stats_cmd(pool: &MySqlPool) -> Result<(), sqlx::Error> {
    let stats = shelf_stats(pool).await?;
    println!("\n{}", "=".repeat(65));
    println!("  📊 货架使用情况");
    println!("{}", "=".repeat(65));
    println!(
        "{:<4} {:<6} {:<4} {:<4} {:<4} {:<4} {:>6}",
        "编号", "货架编码", "区域", "容量", "已用", "剩余", "使用率"
    );
    println!("{}", "-".repeat(65));
    for s in stats {
        let bar_len = (s.usage_rate / 10.0).round() as usize;
        let bar = "█".repeat(bar_len) + &"░".repeat(10 - bar_len);
        println!(
            "{:<6} {:<10} {:<6} {:<6} {:<6} {:<6} {} {:.1}%",
            s.shelf_id,
            s.shelf_code,
            s.area,
            s.capacity,
            s.current_count,
            s.remaining,
            bar,
            s.usage_rate
        );
    }
    Ok(())
}

// ===== 投诉管理 =====

pub async fn register_complaint_cmd(pool: &MySqlPool) -> Result<(), sqlx::Error> {
    println!("\n📋 提交投诉——请输入以下信息：");

    print!("  被投诉的快递单号：");
    io::stdout().flush()?;
    let mut tracking_no = String::new();
    io::stdin().read_line(&mut tracking_no)?;
    let tracking_no = tracking_no.trim();
    if tracking_no.is_empty() {
        println!("⚠️ 快递单号不能为空。");
        return Ok(());
    }

    let package = sqlx::query_as::<_, Package>(
        "SELECT * FROM packages WHERE tracking_no = ?",
    )
    .bind(tracking_no)
    .fetch_optional(pool)
    .await?;

    let pkg = match package {
        Some(p) => p,
        None => {
            println!("⚠️ 未找到单号为 {} 的包裹。", tracking_no);
            return Ok(());
        }
    };

    println!(
        "  包裹信息：{} | 收件人：{} | 快递公司：{} | 状态：{}",
        pkg.tracking_no, pkg.recipient_name, pkg.courier_company, pkg.status
    );

    println!("  投诉类型：");
    println!("    1. 丢件");
    println!("    2. 破损");
    println!("    3. 放错位置");
    println!("    4. 通知不及时");
    println!("    5. 态度差");
    print!("  请选择（1-5）：");
    io::stdout().flush()?;
    let mut type_choice = String::new();
    io::stdin().read_line(&mut type_choice)?;
    let complaint_type = match type_choice.trim() {
        "1" => "丢件",
        "2" => "破损",
        "3" => "放错位置",
        "4" => "通知不及时",
        "5" => "态度差",
        _ => {
            println!("⚠️ 无效的选择。");
            return Ok(());
        }
    };

    print!("  详细描述（可选，直接回车跳过）：");
    io::stdout().flush()?;
    let mut description = String::new();
    io::stdin().read_line(&mut description)?;
    let description = description.trim();

    register_complaint(pool, pkg.package_id, complaint_type, description).await?;
    println!("\n  ✅ 投诉已提交！类型：{}", complaint_type);
    Ok(())
}

// ===== 超期包裹处理 =====

pub async fn overdue_packages_cmd(pool: &MySqlPool) -> Result<(), sqlx::Error> {
    let packages = overdue_packages(pool).await?;
    if packages.is_empty() {
        println!("\n📭 当前没有超期包裹。");
        return Ok(());
    }

    println!("\n⏰ 超期包裹清单（到达超过3天未取）共 {} 条：", packages.len());
    println!(
        "{:<4} {:<14} {:<8} {:<8} {:<8} {}",
        "编号", "快递单号", "收件人", "快递公司", "状态", "到达时间"
    );
    println!("{}", "-".repeat(70));
    for p in &packages {
        println!(
            "{:<6} {:<18} {:<8} {:<10} {:<8} {}",
            p.package_id, p.tracking_no, p.recipient_name, p.courier_company, p.status, p.arrival_time
        );
    }

    print!("\n  是否批量标记为「超期」？(y/n)：");
    io::stdout().flush()?;
    let mut confirm = String::new();
    io::stdin().read_line(&mut confirm)?;
    if confirm.trim().to_lowercase() != "y" {
        println!("  已取消。");
        return Ok(());
    }

    let ids: Vec<i32> = packages.iter().map(|p| p.package_id).collect();
    let count = mark_overdue(pool, &ids).await?;
    println!("\n  ✅ 已将 {} 个包裹标记为「超期」。", count);
    Ok(())
}

#[allow(unused)]
pub async fn sync_shelf_counts_cmd(pool: &MySqlPool) -> Result<(), sqlx::Error> {
    sync_shelf_counts(pool).await?;
    println!("✅ 货架数量已同步。");
    Ok(())
}

// ===== 第11讲：多表联查命令 =====

pub async fn packages_with_courier_cmd(pool: &MySqlPool) -> Result<(), sqlx::Error> {
    let rows = get_packages_with_courier(pool).await?;
    println!("\n{}", "=".repeat(70));
    println!("  📦 包裹及配送快递员（共 {} 条）", rows.len());
    println!("{}", "=".repeat(70));
    println!("{:<16} {:<14} {:<14} {:<14}", "快递单号", "收件人", "快递员", "电话");
    println!("{}", "-".repeat(70));
    for r in rows {
        println!(
            "{:<16} {:<14} {:<14} {:<14}",
            r.tracking_no, r.recipient_name, r.courier_name, r.phone
        );
    }
    Ok(())
}

pub async fn active_couriers_by_area_cmd(pool: &MySqlPool) -> Result<(), sqlx::Error> {
    print!("\n请输入区域（如 A、B、C）：");
    std::io::stdout().flush()?;
    let mut area = String::new();
    std::io::stdin().read_line(&mut area)?;
    let area = area.trim();
    if area.is_empty() {
        println!("⚠️ 区域不能为空。");
        return Ok(());
    }

    let rows = get_active_couriers_by_area(pool, area).await?;
    println!("\n{}", "=".repeat(70));
    println!("  🚚 {}区在职快递员（共 {} 人）", area, rows.len());
    println!("{}", "=".repeat(70));
    println!("{:<6} {:<14} {:<16} {:<10}", "编号", "姓名", "电话", "公司");
    println!("{}", "-".repeat(70));
    for c in rows {
        println!(
            "{:<6} {:<14} {:<16} {:<10}",
            c.courier_id, c.courier_name, c.phone, c.company
        );
    }
    Ok(())
}

pub async fn complaints_with_details_cmd(pool: &MySqlPool) -> Result<(), sqlx::Error> {
    let rows = get_complaints_with_details(pool).await?;
    println!("\n{}", "=".repeat(80));
    println!("  📋 投诉详情（共 {} 条）", rows.len());
    println!("{}", "=".repeat(80));
    println!(
        "{:<4} {:<12} {:<16} {:<14} {:<14} {:<14}",
        "编号", "投诉类型", "包裹单号", "收件人", "快递员", "快递员电话"
    );
    println!("{}", "-".repeat(80));
    for r in rows {
        println!(
            "{:<4} {:<12} {:<16} {:<14} {:<14} {:<14}",
            r.complaint_id, r.complaint_type, r.tracking_no,
            r.recipient_name, r.courier_name, r.courier_phone
        );
    }
    Ok(())
}

pub async fn empty_shelves_cmd(pool: &MySqlPool) -> Result<(), sqlx::Error> {
    let rows = get_empty_shelves(pool).await?;
    println!("\n{}", "=".repeat(60));
    println!("  📭 空闲货架（共 {} 个）", rows.len());
    println!("{}", "=".repeat(60));
    println!("{:<6} {:<12} {:<8} {:<8}", "编号", "货架编码", "区域", "容量");
    println!("{}", "-".repeat(60));
    for s in rows {
        println!(
            "{:<6} {:<12} {:<8} {:<8}",
            s.shelf_id, s.shelf_code, s.area, s.capacity
        );
    }
    Ok(())
}
