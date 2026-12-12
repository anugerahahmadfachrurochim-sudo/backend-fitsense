use laravel::prelude::*;
use serde_json::{Value, json};
use std::collections::BTreeMap;

use crate::http::api;
use crate::http::db::default_connection;
use crate::http::query::query_param;
use crate::localization::Locale;

const SELECT_SQL: &str = "SELECT content_key,page,section,content_type,title,subtitle,body,points,sort_order,version \
                          FROM localized_content \
                          WHERE locale = $1 AND is_active = TRUE \
                          ORDER BY page, sort_order, content_key";

const SELECT_PAGE_SQL: &str = "SELECT content_key,page,section,content_type,title,subtitle,body,points,sort_order,version \
                               FROM localized_content \
                               WHERE locale = $1 AND page = $2 AND is_active = TRUE \
                               ORDER BY sort_order, content_key";

fn row_to_item(row: &laravel::db::Row) -> Value {
    json!({
        "key": row.try_get::<String>("content_key").unwrap_or_default(),
        "page": row.try_get::<String>("page").unwrap_or_default(),
        "section": row.try_get::<String>("section").unwrap_or_default(),
        "contentType": row.try_get::<String>("content_type").unwrap_or_default(),
        "title": row.try_get::<String>("title").unwrap_or_default(),
        "subtitle": row.try_get::<Option<String>>("subtitle").unwrap_or(None),
        "body": row.try_get::<Option<String>>("body").unwrap_or(None),
        "points": row.try_get::<Value>("points").unwrap_or_else(|_| json!([])),
        "sortOrder": row.try_get::<i32>("sort_order").unwrap_or_default(),
        "version": row.try_get::<String>("version").unwrap_or_else(|_| "settings-v1".to_string()),
    })
}

pub async fn settings(request: Request) -> Response {
    let requested_locale = Locale::from_request(&request);
    let page = query_param(&request, "page");
    let request_id = request.id().map(str::to_string);
    let request_id = request_id.as_deref();
    let conn = match default_connection().await {
        Ok(conn) => conn,
        Err(err) => return api::db_error(err, request_id),
    };

    let rows = match page.as_deref() {
        Some(page) => {
            conn.query(SELECT_PAGE_SQL)
                .bind(requested_locale.code().to_string())
                .bind(page.to_string())
                .select()
                .await
        }
        None => {
            conn.query(SELECT_SQL)
                .bind(requested_locale.code().to_string())
                .select()
                .await
        }
    };

    let mut fallback = false;
    let mut rows = match rows {
        Ok(rows) => rows,
        Err(err) => return api::db_error(err, request_id),
    };

    if rows.is_empty() && requested_locale != Locale::Id {
        fallback = true;
        rows = match page.as_deref() {
            Some(page) => {
                conn.query(SELECT_PAGE_SQL)
                    .bind(Locale::Id.code().to_string())
                    .bind(page.to_string())
                    .select()
                    .await
            }
            None => {
                conn.query(SELECT_SQL)
                    .bind(Locale::Id.code().to_string())
                    .select()
                    .await
            }
        }
        .unwrap_or_default();
    }

    let items: Vec<Value> = rows.iter().map(row_to_item).collect();
    let version = items
        .first()
        .and_then(|item| item["version"].as_str())
        .unwrap_or("settings-v1");

    api::ok(json!({
        "locale": requested_locale.code(),
        "fallback": fallback,
        "version": version,
        "page": page,
        "items": items,
    }))
}

const TEXT_SELECT_SQL: &str = "SELECT text_key,page,locale,value,sort_order,version FROM app_text \
     WHERE is_active = TRUE ORDER BY page, sort_order, text_key";

const TEXT_PAGE_SELECT_SQL: &str = "SELECT text_key,page,locale,value,sort_order,version FROM app_text \
     WHERE page = $1 AND is_active = TRUE ORDER BY sort_order, text_key";

type GroupedText = BTreeMap<(String, i32, String), (Option<String>, Option<String>)>;

/// Returns the whole bilingual UI catalog so the mobile language switcher can
/// switch between Indonesian and English without another round trip. Each item
/// carries both locales; `page` narrows the response to one screen or domain.
pub async fn text(request: Request) -> Response {
    let page = query_param(&request, "page");
    let request_id = request.id().map(str::to_string);
    let request_id = request_id.as_deref();
    let conn = match default_connection().await {
        Ok(conn) => conn,
        Err(err) => return api::db_error(err, request_id),
    };

    let rows = match page.as_deref() {
        Some(page) => conn.query(TEXT_PAGE_SELECT_SQL).bind(page.to_string()).select().await,
        None => conn.query(TEXT_SELECT_SQL).select().await,
    };
    let rows = match rows {
        Ok(rows) => rows,
        Err(err) => return api::db_error(err, request_id),
    };

    let mut grouped: GroupedText = BTreeMap::new();
    let mut version = "app-text-v1".to_string();
    for row in &rows {
        let key = row.try_get::<String>("text_key").unwrap_or_default();
        let page_name = row.try_get::<String>("page").unwrap_or_default();
        let locale = row.try_get::<String>("locale").unwrap_or_default();
        let value = row.try_get::<String>("value").unwrap_or_default();
        let order = row.try_get::<i32>("sort_order").unwrap_or_default();
        version = row.try_get::<String>("version").unwrap_or_else(|_| version.clone());
        let slot = grouped.entry((page_name, order, key)).or_insert((None, None));
        match locale.as_str() {
            "id" => slot.0 = Some(value),
            "en" => slot.1 = Some(value),
            _ => {}
        }
    }

    let items: Vec<Value> = grouped
        .into_iter()
        .map(|((page_name, order, key), (id, en))| {
            json!({
                "key": key,
                "page": page_name,
                "id": id,
                "en": en,
                "sortOrder": order,
            })
        })
        .collect();

    api::ok(json!({
        "version": version,
        "page": page,
        "items": items,
    }))
}
