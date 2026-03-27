<img width="1919" height="925" alt="Screenshot 2026-03-27 133828" src="https://github.com/user-attachments/assets/9b462a37-0cad-470d-9fce-e10ca38d2a78" />

# MY-NFT-Access-Control 🎟️

> A Rust-based Soroban smart contract for decentralized NFT access control on the Stellar network.

## 🌐 Live Deployment
This contract is successfully deployed on the Stellar **Testnet**. You can view the contract details, state, and transaction history on the Stellar Expert block explorer:
* **Testnet Contract ID:** [`CAB4S6FWK6SRJDHTGRRJZMJ7FDI3V44DDGAGZIHRSMJX5P5UFY3SWHCF`](https://stellar.expert/explorer/testnet/contract/CAB4S6FWK6SRJDHTGRRJZMJ7FDI3V44DDGAGZIHRSMJX5P5UFY3SWHCF)

## 📖 Project Description  
A lightweight, secure smart contract built on Stellar's Soroban platform using Rust. This project provides a decentralized access control system where user authorization is handled on-chain. It serves as a foundational layer for decentralized applications (dApps) that need to gate content, exclusive features, or real-world events based on ownership of an access credential.

## 🚀 What it does  
This smart contract acts as a digital bouncer. It maintains an on-chain ledger of authorized addresses. An administrator can "grant" or "revoke" access to specific users. Once a user's address is flagged as authorized within the contract's persistent storage, any third-party interface or backend service can instantly verify their access status by calling the `has_access` function. 

## ✨ Features  
* **Admin Authorization:** Secure initialization that locks administrative capabilities to a single, designated Stellar address.
* **Granular Control:** The ability to seamlessly grant or revoke access privileges for individual users.
* **Gas-Efficient Storage:** Utilizes Soroban's persistent storage efficiently to map user addresses to their access rights.
* **Public Verification:** An open read-function that allows frontends or other smart contracts to instantly check if an address has VIP access without requiring gas fees.
