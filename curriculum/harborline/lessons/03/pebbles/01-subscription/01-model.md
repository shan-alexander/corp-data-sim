---
step: 1
name: Write the subscription dimension
description: One row per subscription. ARR is a rate.
learning_note: Annual prepay changes when cash is billed. It does not change ARR.
creates: models/marts/dim_subscription.sql
pass: clear
---

Start the file, apply the ARR lines, and read them before you run.
