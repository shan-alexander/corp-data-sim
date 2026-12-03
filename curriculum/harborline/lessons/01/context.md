---
kind: context
lesson: 1
title: People and accounts
---
# People and accounts

You are the new analytics engineer at Harborline. Harborline sells B2B software. The source systems already hold four years of the company, from 2023-01-01 through 2026-12-31. Your job in this lesson is the people and the account history that every later fact will join to.

You are working in one rbt project, `curriculum/harborline/lessons/01`. The lesson starts on the `dev` branch. A feature branch holds each change. Push publishes `hbl_lesson01_dev_mart`. When every pebble is pushed, the prod release publishes `hbl_lesson01_prod_mart`. The bronze you read is `hbl_analytics_prod_ingest`. That ingest stays as it is for the whole curriculum. Later lessons add models. They do not change these source files.

## Pebbles

The lesson is five pebbles. Each one adds a model. The earlier models stay. The bronze is already in the project. Employees starts on a feature branch, then declares `sources/sources.yaml`, then writes `dim_employee`. Staging for Workday and Salesforce is already in the project. The next pebble opens when the current pebble passes. Commit that pebble from the git terminal: `git status`, `git add -U`, `git commit -m "..."`, `git push`. Snowflake is where you check the counts. The IDE does not score those queries.

1. [Employees](pebbles/01-employee.md) — `dim_employee`, from Workday.
2. [Users](pebbles/02-user.md) — `dim_user`, a Salesforce login joined to the employee.
3. [Contacts](pebbles/03-contact.md) — `dim_contact`, a person at a business.
4. [Account history](pebbles/04-account-history.md) — `tf_account`, one row per version.
5. [The account](pebbles/05-account.md) — `dim_account`, the version plus the keys from the first three pebbles.

## Words this lesson uses

A **key** is the id the warehouse uses to join. `employee_key` is the Workday `worker_id`. `user_key` is the Salesforce `user_id`. `contact_key` is the Salesforce `contact_id`. `account_key` is the Salesforce `account_id`. The source name and the warehouse name are both visible on purpose: Workday says worker, the mart says employee.

**Grain** is what one row means. `dim_employee` is one row per person. `dim_account` is one row per version of a business.

**Status** on a worker, a user, and a NetSuite customer is `active` or `deactivated`. Someone who leaves stays in the table. A churned customer stays in the table.

**Account type** on a version is `prospect`, `customer`, `churned_customer`, or `partner`. A partner platform such as Shopify is an account.

**Contact type** is the current relationship of a person: `contact`, `lead`, `customer`, or `churned_customer`. The contact is one current row. The account is the object that keeps history.

## The company, as it shows up in the tables

Harborline's workers live in Workday. Leaders, finance, GMs, SDRs, CAMs, PAMs, CSRs, and former SDRs have Salesforce users. Engineering and HR are workers with no login.

A business is a Salesforce account. A funnel logo is created as a prospect on the first of a month and, when the deal lands, becomes a customer on the 15th. An opening customer is a customer from the first row. Churn adds a `churned_customer` version and keeps the last CAM. The NetSuite customer row is current: `external_id` equals the Salesforce `account_id`, and churn sets `status` to `deactivated`. The row stays.

A customer version holds `netsuite_customer_id`. A partner version holds `netsuite_vendor_id`. A prospect version holds neither. The partner's vendor row points `external_id` at that partner's Salesforce account id. Operating vendors have an empty `external_id`.

Some names and emails are the word `DELETED`. Identifying info was removed. The ids, keys, amounts, statuses, and types stayed. Keep those rows.

The crosswalk files under `meta/` are the generator's private notes. They are not a database in the warehouse.

## Where you work

This writeup stays in the middle pane. The menu on the left lists these pebbles and your SQL files, and it can fold down to a sliver. The editor is the pane on the right.

Each pebble is a task. **Write** means the TODO lines are yours. **Start** creates the file once and leaves it alone after that. **Fill** means one sharp edge, a rename, a window, or a join, has an **Apply** button. The hint says what that edge is. Apply replaces a `-- TODO:` line and does nothing if that line is already gone. Snowflake, at <http://127.0.0.1:8101>, is the database explorer and the worksheet. The tree, the SQL tab, and the results live there.

`corp-data-sim lesson reset 1` empties `hbl_lesson01_dev_mart`, `hbl_lesson01_prod_mart`, and `runs/harborline/lessons/01`. Your SQL in this project stays. The feature branch for this lesson resets too.

Staging is already in `models/staging`:

- `stg_workday_worker`
- `stg_sfdc_user`
- `stg_sfdc_contact`
- `stg_sfdc_account`

From the repo root, after you add a model:

```text
rbt run -p curriculum/harborline/lessons/01 --format parquet
```

Restart Snowflake so it reloads the catalog. The worksheet opens in `hbl_analytics_prod_ingest.sfdc`. After a push, qualify `hbl_lesson01_dev_mart`. After the prod release, the same tables are in `hbl_lesson01_prod_mart`.

Schemas in the lesson database are `stage`, `transform`, and `mart`. rbt directories are named `staging`, `transforms`, and `marts`. Prefixes are `stg_`, `tf_`, `dim_`, and `fct_`.

Counts below are the full Harborline company, seed 7, 48 months. A run with `--divisor` or `--months` has the same shape and different counts.

The finished project an instructor can read is `curriculum/harborline/project`. Build yours here.

Lesson 2 joins an opportunity to the account version that was true on its close date. Every version you keep in this lesson is there for that join.

Related: [[docs/adr/0013-developer-ide]] [[docs/adr/0011-accounts-keep-history]] [[docs/adr/0010-contacts-carry-commercial-status]] [[curriculum/harborline/lessons/01/pebbles/01-employee]] [[curriculum/harborline/lessons/01/pebbles/02-user]] [[curriculum/harborline/lessons/01/pebbles/03-contact]] [[curriculum/harborline/lessons/01/pebbles/04-account-history]] [[curriculum/harborline/lessons/01/pebbles/05-account]]
