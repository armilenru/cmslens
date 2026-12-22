// SPDX-FileCopyrightText: 2026 Oleg Smirnov
// SPDX-License-Identifier: MIT

use crate::Options;
use crate::scan::{moved_to, scraper_api_url, scraper_api_urls};

/// The ScraperAPI key travels in the query of the request, and the request
/// went over plain http: anyone on the path between the scanner and
/// ScraperAPI could read the key and spend its credits.
#[test]
fn scraper_api_url_uses_https() {
    let opts = Options {
        scraper_api_key: "k&y".to_owned(),
        ..Options::default()
    };
    assert_eq!(
        scraper_api_url(&opts, "https://example.com/?a=1"),
        "https://api.scraperapi.com?api_key=k%26y&url=https%3A%2F%2Fexample.com%2F%3Fa%3D1"
    );
    let opts = Options {
        scraper_api_key: "key".to_owned(),
        scraper_country: "de".to_owned(),
        ..Options::default()
    };
    assert_eq!(
        scraper_api_url(&opts, "https://example.com/?a=1"),
        "https://api.scraperapi.com?api_key=key&url=https%3A%2F%2Fexample.com%2F%3Fa%3D1&country_code=de"
    );
}

/// A site that does not answer at all may be closed to the country the scanner
/// asks from: a Romanian site that drops Russian addresses refuses ScraperAPI's
/// Russian proxy as well. Then a second request goes without the country, and
/// the country's answer still comes first. A site that did answer, with a WAF
/// page, costs one credit as before.
#[test]
fn silent_site_is_also_asked_from_anywhere() {
    let opts = Options {
        scraper_api_key: "key".to_owned(),
        scraper_country: "ru".to_owned(),
        ..Options::default()
    };
    let target = "https://example.ro";
    let local =
        "https://api.scraperapi.com?api_key=key&url=https%3A%2F%2Fexample.ro&country_code=ru";
    let anywhere = "https://api.scraperapi.com?api_key=key&url=https%3A%2F%2Fexample.ro";
    assert_eq!(scraper_api_urls(&opts, target, true), [local, anywhere]);
    assert_eq!(scraper_api_urls(&opts, target, false), [local]);

    let no_country = Options {
        scraper_api_key: "key".to_owned(),
        ..Options::default()
    };
    assert_eq!(scraper_api_urls(&no_country, target, true), [anywhere]);
}

/// A domain that redirects to another one was answered with the other site's
/// platform and not a word about the redirect.
#[test]
fn redirect_to_another_domain_is_named() {
    let cases = [
        ("old.example", "https://www.new.example/", "new.example"),
        ("example.com", "https://www.example.com/", ""),
        ("example.com", "https://shop.example.com/en", ""),
        ("shop.example.com", "https://example.com/", ""),
        ("example.com", "https://notexample.com/", "notexample.com"),
        ("example.com", "", ""),
    ];
    for (domain, url, want) in cases {
        assert_eq!(moved_to(domain, url), want, "{domain} -> {url}");
    }
}
