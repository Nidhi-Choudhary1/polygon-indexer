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
 ##📂 Project Structure
 polygon-indexer/
│
├── Cargo.toml # Rust dependencies & project metadata
├── src/
│ └── main.rs # Entry point (indexer code)
├── schema.sql # Database schema for MySQL
├── .env.example # Example environment variables
├── .gitignore # Ignored files
└── README.md # Project documentation
---
## ⚙️ Setup Instructions

### 1. Install Dependencies
- Install [Rust](https://www.rust-lang.org/tools/install)  
- Install [MySQL](https://dev.mysql.com/downloads/installer/)  
- Install [VS Code](https://code.visualstudio.com/) and the **rust-analyzer** extension  

---
##2. Configure Database

Run the schema file in MySQL:

mysql -u root -p < schema.sql

This will create the required tables.
---
##3. Configure Environment

Create a .env file in the project root:

DATABASE_URL=mysql://root:password@localhost:3306/polygon_indexer
RPC_URL=https://polygon-rpc.com

##4. Build & Run
cargo build
cargo run
---
##📝 Development Notes

All environment variables must be set in .env

Rust dependencies are managed in Cargo.toml

Schema changes should be updated in schema.sql
---
##✅ Deliverables

A Rust-based Polygon indexer

MySQL schema for data persistence

Clear documentation (this README)

Ready-to-run project setup
---
##👩‍💻 Author

Nidhi Choudhary
Polygon Indexer | Rust + MySQL
---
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





