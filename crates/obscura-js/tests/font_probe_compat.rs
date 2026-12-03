use obscura_js::runtime::ObscuraJsRuntime;
use serde_json::json;

#[test]
fn common_font_probe_distinguishes_installed_windows_families() {
    let mut runtime = ObscuraJsRuntime::new();
    runtime.set_dom(obscura_dom::parse_html("<!doctype html><body></body>"));
    runtime.run_page_init();

    let result = runtime
        .evaluate(
            r#"(() => {
                const measure = (family) => {
                    const span = document.createElement('span');
                    span.textContent = 'mmmmmmmmmmlli';
                    span.style.fontSize = '60px';
                    span.style.fontFamily = family;
                    document.body.appendChild(span);
                    const value = [span.offsetWidth, span.offsetHeight];
                    span.remove();
                    return value;
                };
                const fallbacks = {
                    monospace: measure('monospace'),
                    'sans-serif': measure('sans-serif'),
                    serif: measure('serif')
                };
                const installed = [
                    'Arial', 'Segoe UI', 'Cambria', 'Consolas', 'Wingdings'
                ];
                const installedPass = installed.every((family) =>
                    Object.entries(fallbacks).every(([generic, base]) => {
                        const first = measure(family + ', ' + generic);
                        const second = measure(family + ', ' + generic);
                        return JSON.stringify(first) === JSON.stringify(second)
                            && JSON.stringify(first) !== JSON.stringify(base);
                    })
                );
                const unknownFallbackPass = Object.entries(fallbacks).every(
                    ([generic, base]) => JSON.stringify(
                        measure('__obscura_missing_font__, ' + generic)
                    ) === JSON.stringify(base)
                );
                return { installedPass, unknownFallbackPass };
            })()"#,
        )
        .unwrap();

    assert_eq!(
        result,
        json!({
            "installedPass": true,
            "unknownFallbackPass": true
        })
    );
}
