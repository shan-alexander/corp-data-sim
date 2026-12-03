---
step: 2
name: Write the employee dimension
description: One row per worker, including people who have left.
learning_note: The rename from worker to employee is the first decision the mart makes. Later facts join employee_key, not the Workday column.
creates: models/marts/dim_employee.sql
pass: clear
---

Start the model, then replace the TODO with the columns. A commented hint does not finish this step. The file passes when the TODO lines are gone.

```hint
worker_id AS employee_key,
manager_worker_id AS manager_employee_key
```
