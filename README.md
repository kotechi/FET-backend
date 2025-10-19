# [Project Name]

## Problem

1. Banyak freelancer takut tidak dibayar setelah mengirim hasil kerja.
2. Klien juga takut freelancer kabur setelah menerima DP.
3. Platform pihak ketiga (Upwork, Fiverr) memotong biaya besar (10–20%).
4. Tidak ada transparansi kapan dana dilepas dan siapa yang menahan dana.

## Solution

Gunakan smart contract escrow di Stellar Soroban untuk membuat sistem pembayaran aman antara klien dan freelancer. 
1. Klien mengunci token ke smart contract saat proyek dimulai.
2. Smart contract menyimpan dana di escrow.
3. Setelah freelancer menyelesaikan pekerjaan dan klien menyetujui, kontrak otomatis melepaskan dana ke freelancer.
4. Jika terjadi sengketa, pihak mediator (admin) dapat mengembalikan atau melepaskan dana sesuai keputusan.

## Functions

- `initialize()` - Setup
- `create_escrow()` - Klien membuat kontrak escrow dan deposit token
- `start_work()` - Freelancer menerima proyek dan mulai kerja
- `submit_work()` - Freelancer mengunggah hasil pekerjaan
- `approve_work()` - Klien menyetujui hasil dan dana dilepas
- `dispute_escrow()` - Jika tidak puas, klien atau freelancer ajukan sengketa
- `resolve_dispute()` - Arbiter memutuskan dan dana dikirim sesuai hasil sengketa

## Deploy

Contract ID: `<YOUR_ID>`
Network: Stellar Testnet

## Usage

[Include 1-2 command examples]

## Author

[Your Name] - Stellar Indonesia Workshop