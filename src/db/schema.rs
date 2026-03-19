use crate::core::{DbError, Result};
use crate::model::schema::{Column, Index, Schema, SchemaTree, Table, View};
use tokio_postgres::Client;

pub struct SchemaQueries;

impl SchemaQueries {
    pub async fn fetch_all(client: &Client) -> Result<SchemaTree> {
        let mut tree = SchemaTree::new();

        let schema_names = Self::fetch_schemas(client).await?;

        for schema_name in schema_names {
            let mut schema = Schema::new(schema_name.clone());

            schema.tables = Self::fetch_tables(client, &schema_name).await?;
            schema.views = Self::fetch_views(client, &schema_name).await?;

            tree.add_schema(schema);
        }

        Ok(tree)
    }

    async fn fetch_schemas(client: &Client) -> Result<Vec<String>> {
        let sql = r#"
            SELECT schema_name
            FROM information_schema.schemata
            WHERE schema_name NOT IN ('pg_catalog', 'information_schema', 'pg_toast')
            AND schema_name NOT LIKE 'pg_temp%'
            AND schema_name NOT LIKE 'pg_toast_temp%'
            ORDER BY schema_name
        "#;

        let rows = client
            .query(sql, &[])
            .await
            .map_err(|e| DbError::SchemaError(e.to_string()))?;

        Ok(rows.into_iter().map(|row| row.get(0)).collect())
    }

    async fn fetch_tables(client: &Client, schema: &str) -> Result<Vec<Table>> {
        let sql = r#"
            SELECT table_name
            FROM information_schema.tables
            WHERE table_schema = $1
            AND table_type = 'BASE TABLE'
            ORDER BY table_name
        "#;

        let rows = client
            .query(sql, &[&schema])
            .await
            .map_err(|e| DbError::SchemaError(e.to_string()))?;

        let mut tables = Vec::new();

        for row in rows {
            let table_name: String = row.get(0);
            let columns = Self::fetch_columns(client, schema, &table_name).await?;
            let indexes = Self::fetch_indexes(client, schema, &table_name).await?;

            let estimated_rows = Self::estimate_row_count(client, schema, &table_name)
                .await
                .unwrap_or(0);

            tables.push(Table {
                schema: schema.to_string(),
                name: table_name,
                columns,
                estimated_rows,
                indexes,
            });
        }

        Ok(tables)
    }

    async fn fetch_columns(client: &Client, schema: &str, table: &str) -> Result<Vec<Column>> {
        let sql = r#"
            SELECT
                c.column_name,
                c.data_type,
                c.is_nullable = 'YES' as is_nullable,
                c.column_default,
                EXISTS (
                    SELECT 1 FROM information_schema.table_constraints tc
                    JOIN information_schema.constraint_column_usage ccu
                        ON tc.constraint_name = ccu.constraint_name
                    WHERE tc.table_schema = c.table_schema
                    AND tc.table_name = c.table_name
                    AND tc.constraint_type = 'PRIMARY KEY'
                    AND ccu.column_name = c.column_name
                ) as is_primary_key
            FROM information_schema.columns c
            WHERE c.table_schema = $1
            AND c.table_name = $2
            ORDER BY c.ordinal_position
        "#;

        let rows = client
            .query(sql, &[&schema, &table])
            .await
            .map_err(|e| DbError::SchemaError(e.to_string()))?;

        Ok(rows
            .into_iter()
            .map(|row| Column {
                name: row.get(0),
                data_type: row.get(1),
                is_nullable: row.get(2),
                default_value: row.get(3),
                is_primary_key: row.get(4),
            })
            .collect())
    }

    async fn fetch_indexes(client: &Client, schema: &str, table: &str) -> Result<Vec<Index>> {
        let sql = r#"
            SELECT
                i.relname as index_name,
                am.amname as index_type,
                ix.indisunique as is_unique,
                ix.indisprimary as is_primary,
                ARRAY_AGG(a.attname ORDER BY array_position(ix.indkey, a.attnum)) as columns
            FROM pg_index ix
            JOIN pg_class i ON i.oid = ix.indexrelid
            JOIN pg_class t ON t.oid = ix.indrelid
            JOIN pg_namespace n ON n.oid = t.relnamespace
            JOIN pg_am am ON am.oid = i.relam
            JOIN pg_attribute a ON a.attrelid = t.oid AND a.attnum = ANY(ix.indkey)
            WHERE n.nspname = $1
            AND t.relname = $2
            GROUP BY i.relname, am.amname, ix.indisunique, ix.indisprimary
            ORDER BY i.relname
        "#;

        let rows = client
            .query(sql, &[&schema, &table])
            .await
            .map_err(|e| DbError::SchemaError(e.to_string()))?;

        Ok(rows
            .into_iter()
            .map(|row| Index {
                name: row.get(0),
                columns: row.get::<_, Vec<String>>(4),
                is_unique: row.get(2),
                is_primary: row.get(3),
            })
            .collect())
    }

    async fn fetch_views(client: &Client, schema: &str) -> Result<Vec<View>> {
        let sql = r#"
            SELECT table_name, view_definition
            FROM information_schema.views
            WHERE table_schema = $1
            ORDER BY table_name
        "#;

        let rows = client
            .query(sql, &[&schema])
            .await
            .map_err(|e| DbError::SchemaError(e.to_string()))?;

        Ok(rows
            .into_iter()
            .map(|row| View {
                schema: schema.to_string(),
                name: row.get(0),
                definition: row.get(1),
            })
            .collect())
    }

    async fn estimate_row_count(client: &Client, _schema: &str, table: &str) -> Result<i64> {
        let sql = format!(
            "SELECT reltuples::BIGINT FROM pg_class WHERE relname = '{}'",
            table
        );

        let row = client
            .query_one(&sql, &[])
            .await
            .map_err(|e| DbError::SchemaError(e.to_string()))?;

        Ok(row.get(0))
    }
}
