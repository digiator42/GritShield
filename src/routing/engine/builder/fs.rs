use crate::routing::engine::Router;
use crate::routing::file_system::FILE_ROUTING_REGISTRY;
use crate::info;
use colored::*;
use std::fs;
use std::path::Path;

fn method_color(method: &str) -> colored::ColoredString {
    match method {
        "GET" => method.green(),
        "POST" => method.blue(),
        "PUT" => method.yellow(),
        "DELETE" => method.red(),
        "PATCH" => method.magenta(),
        _ => method.white(),
    }
}

/// Converts a page file's relative path (extension already stripped) into a
/// route pattern:
/// - `index` / `…/index` → the directory itself
/// - `[name]` segment → `:name` single-segment parameter
/// - `[..name]` / `[...name]` segment → `**` trailing catch-all (matches
///   zero or more segments, captures nothing — handlers derive the
///   remainder from the request path)
/// - leading `_name` segment → `:name` parameter (legacy convention)
fn file_route_url(relative_str: &str) -> String {
    let url_route = if relative_str == "index" {
        "/".to_string()
    } else if let Some(dir) = relative_str.strip_suffix("/index") {
        format!("/{dir}")
    } else {
        format!("/{relative_str}")
    };

    url_route
        .split('/')
        .map(|segment| {
            if segment.starts_with("[..") {
                "**".to_string()
            } else if let Some(rest) = segment.strip_prefix('_') {
                format!(":{rest}")
            } else {
                segment.replace('[', ":").replace(']', "")
            }
        })
        .collect::<Vec<_>>()
        .join("/")
}

impl Router {

    /// Seamlessly crawls a filesystem folder, computes URL paths,
    /// and mounts handlers dynamically.
    pub fn mount_file_routes<P: AsRef<Path>>(
        mut self,
        folder_path: P,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let base_path = folder_path.as_ref().to_path_buf();
        self.crawl_directory(&base_path, &base_path)?;
        Ok(self)
    }

    fn crawl_directory(&mut self, current_dir: &Path, base_dir: &Path) -> std::io::Result<()> {
        if current_dir.is_dir() {
            for entry in fs::read_dir(current_dir)? {
                let entry = entry?;
                let path = entry.path();

                if path.file_name().map_or(false, |name| name == "404.rs") {
                    // Skip it! We attach it explicitly as an engine fallback instead
                    continue;
                }

                if path.is_dir() {
                    // Recursively crawl nested folders (e.g., pages/api)
                    self.crawl_directory(&path, &base_dir)?;
                } else if path.is_file() && path.extension().map_or(false, |ext| ext == "rs") {
                    self.process_page_file(&path, base_dir);
                }
            }
        }
        Ok(())
    }

    // Update file-system crawlers to pass down macro role parameters
    fn process_page_file(&mut self, file_path: &Path, base_dir: &Path) {
        let file_key = file_path.to_string_lossy().replace("\\", "/");
        let relative = file_path.strip_prefix(base_dir).unwrap().with_extension("");
        let relative_str = relative.to_string_lossy().replace("\\", "/");

        let url_route = file_route_url(&relative_str);

        if let Ok(registry) = FILE_ROUTING_REGISTRY.lock() {
            if let Some(registered) = registry.get(&file_key) {
                info!(
                    "[FBS-ROUTER] >>: {:<30} {} [{:<6}] {}",
                    file_key,
                    format!("->").green(),
                    method_color(&format!("{:?}", registered.method)),
                    url_route
                );
                let handler_instance = (registered.handler_factory)();

                // Seamless integration: file-system pages now pipe their macro roles straight into the trie!
                self.add_route(
                    registered.method,
                    &url_route,
                    handler_instance,
                    registered.required_role,
                );
            }
        }
    }

}

#[cfg(test)]
mod tests {
    use super::file_route_url;

    #[test]
    fn index_files_map_to_directory() {
        assert_eq!(file_route_url("index"), "/");
        assert_eq!(file_route_url("blog/index"), "/blog");
    }

    #[test]
    fn bracket_params_become_named_params() {
        assert_eq!(file_route_url("users/[id]"), "/users/:id");
        assert_eq!(
            file_route_url("users/[id]/posts/[pid]"),
            "/users/:id/posts/:pid"
        );
    }

    #[test]
    fn dotdot_brackets_become_catch_all() {
        assert_eq!(file_route_url("api/[..path]"), "/api/**");
        assert_eq!(file_route_url("docs/[...slug]"), "/docs/**");
    }

    #[test]
    fn leading_underscore_becomes_param() {
        assert_eq!(file_route_url("users/_id"), "/users/:id");
    }
}