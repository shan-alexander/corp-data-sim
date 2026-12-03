---
pebble: 3
title: Contacts
model: dim_contact
layer: mart
task: fill
---
# Contacts

A contact is a person at a business, not a Harborline employee. One account has a primary person and may have more. The primary person's `contact_type` follows the account's current relationship. Extra people stay `contact`.

This dimension is current. Account history is the next pebble. A person does not grow a new row when the account moves from prospect to customer.

## Add this model

`models/marts/dim_contact.sql`

One row per contact. `contact_key` is `contact_id`. `account_key` is `account_id`. Read `stg_sfdc_contact`. Keep first name, last name, email, title, and `contact_type`.

`is_primary` arrives as the text `true` or `false`. Store a boolean.

`contact_type` is `contact`, `lead`, `customer`, or `churned_customer`. A prospect's primary person is a `lead`. A partner's primary person is a `contact`. A customer's primary person is a `customer`. A churned customer's primary person is a `churned_customer`.

Declare `not_null` on `contact_key`, `account_key`, `contact_type`, and `is_primary`, and `unique` on `contact_key`.

Some names and emails are `DELETED`. Those people still have a contact id. Keep the row.

## Done when

```sql
SELECT COUNT(*) AS contacts
FROM hbl_lesson01_dev_mart.mart.dim_contact;
```

The full company has 274109 contacts.

```sql
SELECT is_primary, COUNT(*) AS contacts
FROM hbl_lesson01_dev_mart.mart.dim_contact
GROUP BY is_primary;
```

`is_primary` comes back as a boolean. Both values are present, because many accounts have an extra person.

```sql
SELECT contact_type, COUNT(*) AS contacts
FROM hbl_lesson01_dev_mart.mart.dim_contact
GROUP BY contact_type;
```

The four types are `contact`, `lead`, `customer`, and `churned_customer`.

<details>
<summary>Hint</summary>

`contact_key` is `contact_id`. `account_key` is `account_id`. `is_primary = 'true'` is the boolean. Pass `contact_type` through. The source value is already the current relationship.

</details>

Next: [Account history](04-account-history.md).

```sql skeleton
---
description: One row per person on an account.
grain: [contact_key]
unique_key: [contact_key]
tests:
  not_null: [contact_key, account_key, contact_type, is_primary]
  unique: [contact_key]
  fail_on_error: true
---
SELECT
    contact_id AS contact_key,
    account_id AS account_key,
    first_name,
    last_name,
    email,
    title,
    contact_type,
    -- TODO: primary
FROM {{ ref('stg_sfdc_contact') }}
```

```sql helper primary
    is_primary = 'true' AS is_primary
```

Related: [[curriculum/harborline/lessons/01/context]] [[curriculum/harborline/lessons/01/pebbles/02-user]] [[curriculum/harborline/lessons/01/pebbles/04-account-history]] [[docs/adr/0013-developer-ide]] [[docs/adr/0010-contacts-carry-commercial-status]]
