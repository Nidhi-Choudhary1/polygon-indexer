# polygon-indexer
Real-time Polygon Blockchain Data Indexer using Rust and MySQL
# Real-time Polygon Blockchain Data Indexer

## 📌 Introduction
This project implements a real-time blockchain data indexer on the Polygon Network.  
It processes raw blockchain data, extracts POL token transfers, and calculates cumulative net-flows to Binance addresses.

---

## 📊 Key Metrics & Deliverables
- Metric: Cumulative Net-Flows to Binance  
- Deliverables:
  1. Schema Design & Implementation (MySQL)
  2. Rust Indexing Logic
  3. Data Transformation Flow
  4. Query Mechanism
  5. Scalability Strategy
  6. No Backfill (only real-time indexing)
  7. Presentation of schema & architecture

---

## ⚙️ Technology Stack
- Blockchain: Polygon Network
- Token: POL
- Database: MySQL
- Programming Language: Rust
- Data Sources: Polygon RPC Access

---
1.Setup & Run
CREATE DATABASE polygon_indexer;
USE polygon_indexer;
SOURCE schema.sql;

2. Configure MySQL credentials in .env file:
DB_HOST=localhost
DB_USER=root
DB_PASS=yourpassword
DB_NAME=polygon_indexer

3.Run Rust application:
cargo run



## 🗄 Database Schema (MySQL)
```sql
CREATE TABLE transactions (
    id BIGINT AUTO_INCREMENT PRIMARY KEY,
    block_number BIGINT,
    tx_hash VARCHAR(100) UNIQUE,
    from_address VARCHAR(100),
    to_address VARCHAR(100),
    amount DECIMAL(38,18),
    timestamp DATETIME
);

CREATE TABLE net_flows (
    id BIGINT AUTO_INCREMENT PRIMARY KEY,
    binance_address VARCHAR(100),
    cumulative_flow DECIMAL(38,18),
    last_updated DATETIME
);
##
----





