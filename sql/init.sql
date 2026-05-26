DROP DATABASE IF EXISTS express_station;
CREATE DATABASE express_station CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
USE express_station;

-- 货架表
CREATE TABLE shelves (
    shelf_id INT AUTO_INCREMENT PRIMARY KEY,
    shelf_code VARCHAR(20) NOT NULL UNIQUE,
    area VARCHAR(20) NOT NULL,
    capacity INT NOT NULL,
    current_count INT NOT NULL DEFAULT 0
);

-- 包裹表
CREATE TABLE packages (
    package_id INT AUTO_INCREMENT PRIMARY KEY,
    tracking_no VARCHAR(50) NOT NULL UNIQUE,
    recipient_name VARCHAR(50) NOT NULL,
    recipient_phone VARCHAR(20) NOT NULL,
    shelf_id INT,
    courier_company VARCHAR(50) NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT '待取件',
    arrival_time DATETIME NOT NULL,
    pickup_time DATETIME DEFAULT NULL,
    pickup_code VARCHAR(20) NOT NULL,
    FOREIGN KEY (shelf_id) REFERENCES shelves(shelf_id) ON DELETE SET NULL
);

-- 投诉表
CREATE TABLE complaints (
    complaint_id INT AUTO_INCREMENT PRIMARY KEY,
    package_id INT NOT NULL,
    complaint_type VARCHAR(50) NOT NULL,
    description TEXT,
    status VARCHAR(20) NOT NULL DEFAULT '待处理',
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (package_id) REFERENCES packages(package_id) ON DELETE CASCADE
);

-- 插入货架
INSERT INTO shelves (shelf_code, area, capacity) VALUES
('A-01', 'A区', 50),
('A-02', 'A区', 50),
('B-01', 'B区', 40),
('B-02', 'B区', 40),
('C-01', 'C区', 30),
('C-02', 'C区', 30);

-- 插入包裹（第五讲 Part 3 的 15 个包裹）
INSERT INTO packages (tracking_no, recipient_name, recipient_phone, shelf_id, courier_company, status, arrival_time, pickup_time, pickup_code) VALUES
('SF2026001', '张三', '13800001111', 1, '顺丰', '已取件', '2026-03-25 09:00:00', '2026-03-25 14:30:00', '582916'),
('ZT2026001', '李四', '13800002222', 1, '中通', '待取件', '2026-03-25 09:30:00', NULL, '173042'),
('YT2026001', '王五', '13800003333', 2, '圆通', '待取件', '2026-03-25 10:00:00', NULL, '294518'),
('JD2026001', '赵六', '13800004444', 2, '京东', '已取件', '2026-03-25 10:30:00', '2026-03-25 16:00:00', '837261'),
('YD2026001', '孙七', '13800005555', 3, '韵达', '超期', '2026-03-20 08:00:00', NULL, '461029'),
('SF2026002', '周八', '13800006666', 3, '顺丰', '待取件', '2026-03-26 09:00:00', NULL, '715384'),
('ZT2026002', '吴九', '13800007777', 4, '中通', '已退回', '2026-03-22 11:00:00', NULL, '928653'),
('YT2026002', '郑十', '13800008888', 4, '圆通', '待取件', '2026-03-26 10:30:00', NULL, '346172'),
('SF2026003', '张三', '13800001111', 5, '顺丰', '待取件', '2026-03-26 11:00:00', NULL, '502847'),
('JD2026002', '李四', '13800002222', 5, '京东', '待取件', '2026-03-26 13:00:00', NULL, '693157'),
('ZT2026003', '陈十一', '13800009999', 1, '中通', '超期', '2026-03-19 15:00:00', NULL, '184726'),
('YD2026002', '林十二', '13800010000', 2, '韵达', '待取件', '2026-03-26 14:00:00', NULL, '275483'),
('SF2026004', '王五', '13800003333', 6, '顺丰', '已取件', '2026-03-24 09:00:00', '2026-03-24 18:00:00', '816394'),
('ZT2026004', '赵六', '13800004444', 6, '中通', '待取件', '2026-03-26 15:00:00', NULL, '429561'),
('YT2026003', '张三', '13800001111', 3, '圆通', '待取件', '2026-03-26 16:00:00', NULL, '657238');

-- 更新货架当前数量（仅未取走包裹）
UPDATE shelves s SET current_count = (
    SELECT COUNT(*) FROM packages p 
    WHERE p.shelf_id = s.shelf_id AND p.status IN ('待取件', '超期')
);

-- 插入投诉
INSERT INTO complaints (package_id, complaint_type, description, status, created_at) VALUES
(5, '通知不及时', '包裹到了3天才收到短信通知', '待处理', '2026-03-23 10:00:00'),
(7, '放错位置', '包裹标签写B区，实际放在了C区，找了半天', '已解决', '2026-03-23 14:00:00'),
(5, '超时未处理', '投诉了2天了还没人管', '待处理', '2026-03-25 09:00:00'),
(11, '通知不及时', '包裹到了一周才通知', '处理中', '2026-03-26 08:00:00');
