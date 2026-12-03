---
step: 1
name: Declare the sources
description: Name the ingest database the project reads.
learning_note: Declaring a source is the contract the rest of the project joins to. Staging models can change shape. The database name stays.
creates: sources/sources.yaml
pass: contains
contains: hbl_analytics_prod_ingest
---

The YAML names the warehouse the staging models read. rbt still finds each extract from the staging header. This file is the declaration you will keep using as the project grows.

```hint
version: 2
sources:
  - name: sfdc
    tables:
      - name: account
      - name: user
      - name: contact
```

```hint
    database: hbl_analytics_prod_ingest
```
