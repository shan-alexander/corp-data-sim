# Lesson 1: People and accounts

The brief lives in [context.md](context.md). That file is the middle pane in the Developer IDE. The five pebbles are the chapters. Employees starts with three steps: a feature branch, `sources/sources.yaml`, then `dim_employee`. Each pebble adds a model to this same rbt project. Push publishes `hbl_lesson01_dev_mart`. The prod release publishes `hbl_lesson01_prod_mart`.

1. [Employees](pebbles/01-employee.md) — `dim_employee`
2. [Users](pebbles/02-user.md) — `dim_user`
3. [Contacts](pebbles/03-contact.md) — `dim_contact`
4. [Account history](pebbles/04-account-history.md) — `tf_account`
5. [The account](pebbles/05-account.md) — `dim_account`

Staging is already in `models/staging`: `stg_workday_worker`, `stg_sfdc_user`, `stg_sfdc_contact`, `stg_sfdc_account`. Push publishes `hbl_lesson01_dev_mart`. The bronze it reads is `hbl_analytics_prod_ingest`.

```text
corp-data-sim lesson reset 1
rbt run -p curriculum/harborline/lessons/01 --format parquet
```

Reset empties the lesson database and `runs/harborline/lessons/01`. The SQL in this directory stays. Restart Snowflake after the run. The finished models are in `curriculum/harborline/project`.

The Developer IDE is [ADR-0013](../../../docs/adr/0013-developer-ide.md). Steps inside a pebble are [ADR-0014](../../../docs/adr/0014-lesson-steps.md). Snowflake stays the database explorer and the worksheet.

Related: [[curriculum/harborline/lessons/01/context]] [[curriculum/harborline/lessons/01/pebbles/01-employee]] [[curriculum/harborline/lessons/01/pebbles/02-user]] [[curriculum/harborline/lessons/01/pebbles/03-contact]] [[curriculum/harborline/lessons/01/pebbles/04-account-history]] [[curriculum/harborline/lessons/01/pebbles/05-account]] [[docs/adr/0010-contacts-carry-commercial-status]] [[docs/adr/0011-accounts-keep-history]] [[docs/adr/0013-developer-ide]] [[docs/adr/0014-lesson-steps]]
