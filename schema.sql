CREATE DATABASE IF NOT EXISTS indexer;
USE indexer;

CREATE TABLE IF NOT EXISTS blocks (
  number BIGINT PRIMARY KEY,
  hash VARCHAR(66) NOT NULL,
  parent_hash VARCHAR(66),
  timestamp BIGINT,
  tx_count INT
);

CREATE TABLE IF NOT EXISTS transactions (
  hash VARCHAR(66) PRIMARY KEY,
  block_number BIGINT,
  from_address VARCHAR(42),
  to_address VARCHAR(42),
  value VARCHAR(78),
  nonce INT,
  gas BIGINT,
  input TEXT,
  FOREIGN KEY (block_number) REFERENCES blocks(number)
);
`
