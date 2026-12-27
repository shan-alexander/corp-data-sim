---
description: One row per day from 2018-01-01 through 2027-12-31. Generated in the warehouse. No source system owns the calendar.
grain: [date_key]
unique_key: [date_key]
tests:
  not_null: [date_key, year, quarter, month, month_name, day, day_of_week, is_weekend]
  unique: [date_key]
  fail_on_error: true
columns:
  date_key:
    description: ISO date, YYYY-MM-DD, so it joins a text close date
  year:
    description: Calendar year
  quarter:
    description: 1 through 4
  month:
    description: 1 through 12
  month_name:
    description: English month name
  day:
    description: Day of the month
  day_of_week:
    description: 0 is Sunday and 6 is Saturday
  is_weekend:
    description: True on Saturday and Sunday
---
SELECT
    to_char(datum, '%Y-%m-%d') AS date_key,
    CAST(date_part('year', datum) AS INTEGER) AS year,
    CAST(date_part('quarter', datum) AS INTEGER) AS quarter,
    CAST(date_part('month', datum) AS INTEGER) AS month,
    TRIM(to_char(datum, '%B')) AS month_name,
    CAST(date_part('day', datum) AS INTEGER) AS day,
    CAST(date_part('dow', datum) AS INTEGER) AS day_of_week,
    CAST(date_part('dow', datum) AS INTEGER) IN (0, 6) AS is_weekend
FROM (
    SELECT value AS datum
    FROM generate_series(
        DATE '2018-01-01',
        DATE '2027-12-31',
        INTERVAL '1 day'
    )
) AS calendar
