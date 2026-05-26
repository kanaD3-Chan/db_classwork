use std::io::{self, Write};

mod models;
mod sqls;
mod utils;

use sqls::create_pool;
use utils::*;

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let pool = create_pool().await.unwrap();

    loop {
        print!(
            r#"===== 🏪 校园快递驿站管理系统 =====
1. 📦 查询所有包裹
2. 📥 包裹入库
3. 📤 取件登记
4. 🔍 搜索包裹
5. 📊 货架统计
6. 📋 提交投诉
7. ⏰ 超期包裹
8. 🚚 包裹-快递员联查
9. 🗺️ 区域快递员查询
10. 📝 投诉详情联查
11. 📭 空闲货架查询
0. 退出系统
================================
请输入操作编号："#
        );
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        let nums: Vec<i32> = input
            .split_whitespace()
            .map(|s| s.parse().unwrap_or_default())
            .collect();

        let choice = nums[0];
        std::process::Command::new("clear").status().ok();
        match choice {
            1 => {
                if let Err(e) = query_all_packages_cmd(&pool).await {
                    println!("⚠️ 操作出错：{}", e);
                }
            }

            2 => {
                if let Err(e) = register_package_cmd(&pool).await {
                    println!("⚠️ 操作出错：{}", e);
                }
            }

            3 => {
                if let Err(e) = pickup_package_cmd(&pool).await {
                    println!("⚠️ 操作出错：{}", e);
                }
            }

            4 => {
                if let Err(e) = search_package_cmd(&pool).await {
                    println!("⚠️ 操作出错：{}", e);
                }
            }

            5 => {
                if let Err(e) = shelf_stats_cmd(&pool).await {
                    println!("⚠️ 操作出错：{}", e);
                }
            }

            6 => {
                if let Err(e) = register_complaint_cmd(&pool).await {
                    println!("⚠️ 操作出错：{}", e);
                }
            }

            7 => {
                if let Err(e) = overdue_packages_cmd(&pool).await {
                    println!("⚠️ 操作出错：{}", e);
                }
            }

            8 => {
                if let Err(e) = packages_with_courier_cmd(&pool).await {
                    println!("⚠️ 操作出错：{}", e);
                }
            }

            9 => {
                if let Err(e) = active_couriers_by_area_cmd(&pool).await {
                    println!("⚠️ 操作出错：{}", e);
                }
            }

            10 => {
                if let Err(e) = complaints_with_details_cmd(&pool).await {
                    println!("⚠️ 操作出错：{}", e);
                }
            }

            11 => {
                if let Err(e) = empty_shelves_cmd(&pool).await {
                    println!("⚠️ 操作出错：{}", e);
                }
            }

            0 => {
                return Ok(());
            }

            _ => {
                println!("Wrong choice!!!");
            }
        }
    }
}
