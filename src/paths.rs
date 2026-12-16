//! Path hygiene for anything that reaches the docs or the committed map.

/// Drop query values long enough to be a token: an app install URL carries a
/// signed JWT, and nothing that lands in a document should carry one.
pub fn clean(path: &str) -> String {
    let Some((base, query)) = path.split_once('?') else {
        return path.to_string();
    };
    let kept: Vec<&str> = query
        .split('&')
        .filter(|pair| pair.split_once('=').map(|(_, v)| v.len() < 80).unwrap_or(true))
        .collect();
    if kept.is_empty() {
        base.to_string()
    } else {
        format!("{base}?{}", kept.join("&"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step_queries_survive_and_tokens_do_not() {
        assert_eq!(clean("/manage/products/import?step=1"), "/manage/products/import?step=1");
        assert_eq!(clean("/manage/app/1?expressInstallUrl=eyJhbGciOi"), "/manage/app/1?expressInstallUrl=eyJhbGciOi");
        let token = "a".repeat(200);
        assert_eq!(clean(&format!("/manage/app/58914?expressInstallUrl={token}")), "/manage/app/58914");
        assert_eq!(clean("/manage/x?step=1&token=abcdefghij"), "/manage/x?step=1&token=abcdefghij");
    }
}
