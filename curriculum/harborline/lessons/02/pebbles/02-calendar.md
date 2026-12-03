---
pebble: 2
title: Calendar
model: dim_date
layer: mart
task: fill
---
# Calendar

No source system owns a date table. You generate one. Cover 2018-01-01 through 2027-12-31, the earliest hire through the latest expected close.

`date_key` is the text `YYYY-MM-DD`, because `close_date` is text. `day_of_week` uses 0 for Sunday and 6 for Saturday. `is_weekend` is those two days. `month_name` is the English month.

The series column in this engine is `value`. Name it `datum` in the inner query. The select list, the `to_char` key, and the `date_part` columns are yours. Apply only inserts the series.

<details>
<summary>Hint</summary>

Apply inserts `SELECT value AS datum FROM generate_series(DATE '2018-01-01', DATE '2027-12-31', INTERVAL '1 day')`.

On `-- TODO: columns`, `to_char(datum, '%Y-%m-%d')` is `date_key`. Cast `date_part` of `year`, `quarter`, `month`, `day`, and `dow` to integer. `dow` is 0 on Sunday. `TRIM(to_char(datum, '%B'))` is `month_name`. `is_weekend` is that `dow` in `(0, 6)`.

</details>

`not_null` on every column. `unique` on `date_key`.

## Done when

```sql
SELECT COUNT(*) AS days
FROM hbl_lesson02_dev_mart.mart.dim_date;
```

3652 days.

```sql
SELECT date_key, day_of_week, is_weekend
FROM hbl_lesson02_dev_mart.mart.dim_date
WHERE date_key IN ('2018-01-01', '2018-01-06', '2018-01-07', '2027-12-31');
```

2018-01-01 is a Monday, `day_of_week` 1. The 6th is Saturday and the 7th is Sunday, both weekends. 2027-12-31 is a Friday, `day_of_week` 5.

```sql skeleton
---
description: One row per day from 2018-01-01 through 2027-12-31.
grain: [date_key]
unique_key: [date_key]
tests:
  not_null: [date_key, year, quarter, month, month_name, day, day_of_week, is_weekend]
  unique: [date_key]
  fail_on_error: true
---
SELECT
    -- TODO: columns
FROM (
    -- TODO: calendar
) AS calendar
```

```sql helper calendar
    SELECT value AS datum
    FROM generate_series(
        DATE '2018-01-01',
        DATE '2027-12-31',
        INTERVAL '1 day'
    )
```

Next: [Opportunity](03-opportunity.md).

Related: [[curriculum/harborline/lessons/02/context]] [[docs/adr/0012-opportunities-quote-products]] [[docs/adr/0013-developer-ide]]
