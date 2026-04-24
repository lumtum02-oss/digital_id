# Project Title

Digital ID – A Decentralized Identity Verification Smart Contract on Stellar

## Project Vision

This project demonstrates a **decentralized identity verification system** built on Stellar using Soroban smart contracts. It provides a secure, transparent way to:
- Register and manage digital identities on-chain
- Allow users to control and update their own identity data
- Enable third-party verification of identity claims

The goal is to provide a foundation for identity verification dApps on the Stellar network.

---

## Description

A Soroban smart contract that manages decentralized identity verification on Stellar. Users can register identities, update their information, and verifiers can check identity status on-chain.

---

## Features

### 1. Identity Registration
- Admin can register new identities with name, date of birth, and document hash
- Each identity is permanently stored on the blockchain
- Document hash provides tamper-evident verification

### 2. Self-Sovereign Updates
- Users can update their own identity information
- Updates require user authentication
- Verification status is preserved across updates

### 3. On-chain Verification
- Verifiers can check if an identity is registered
- Identity info (name, DOB, document hash) retrievable on-chain
- Fully transparent and auditable

### 4. Secure Storage
- Identity data stored permanently on Stellar blockchain
- No central authority controls the data
- Cryptographic guarantees through Soroban SDK

---

## Contract Functions

- `init()` – Initialize the contract
- `register_id(owner, name, dob, document_hash)` – Admin registers an identity
- `update_id(owner, name, dob, document_hash)` – User updates their identity
- `verify_id(owner)` – Check if identity is registered
- `get_id_info(owner)` – Retrieve identity information (name, dob, document_hash)

---

## Contract

- **Contract ID**: [CCWSQOQ5YL3DE7ISEX3CBBRKSOIQJ4LMIGIR63QP2DHDFMNGIPZVXDTB](https://stellar.expert/explorer/testnet/tx/95d0667bc5c6639c8b410c713cc89b11bda87e0811eae8bd712a967771bd1e61)
![screenshot](https://i.ibb.co/21MbK7zm/image.png)

---

## Future Scopes

### 1. Verification Authority
- Add admin-only functions to mark identities as verified
- Implement multi-level verification (basic, enhanced, KYC)

### 2. Document Verification Integration
- Integrate with off-chain document verification services
- Support multiple document types

### 3. Access Control
- Add role-based access (admin, verifier, user)
- Implement consent-based data sharing

### 4. Compliance Features
- Add GDPR-compliant data retrieval and deletion
- Implement data portability standards

### 5. Frontend dApp
- Build a web interface for identity registration and management
- Integrate with Stellar wallets for authentication

### 6. Multi-Signature Support
- Require multiple verifiers for high-assurance identities
- Implement threshold signatures for admin actions

---

## Profile

- **Name:** lumtum02