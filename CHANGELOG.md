# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project follows
[Semantic Versioning](https://semver.org/) (0.x releases may change the API between minor versions).

## [0.1.6] - 2026-12-25

### Changed

- Accept Laravel Rust 0.5 as well as 0.1 to 0.4 (`laravel-rust = ">=0.1, <0.6"`). No code changes; the package builds
  and its tests pass on 0.5.

## [0.1.5] - 2026-12-18

### Changed

- The `laravel` feature now accepts Laravel Rust 0.4 as well as 0.1 to 0.3 (`laravel-rust = ">=0.1, <0.5"`). No
  code changes; the package builds and its tests pass on 0.4.

## [0.1.4] - 2026-12-09

### Changed

- The `laravel` feature now accepts Laravel Rust 0.3 as well as 0.1 and 0.2 (`laravel-rust = ">=0.1, <0.4"`). No
  code changes; the package builds and its tests pass on 0.3.

## [0.1.3] - 2026-12-05

### Changed

- The `laravel` feature now accepts Laravel Rust 0.2 as well as 0.1 (`laravel-rust = ">=0.1, <0.3"`). The package
  builds and its tests pass on both lines.

### Fixed

- The `CurrentTrail` extractor found no route, and so gave an empty trail, on Laravel Rust 0.1.5 and later, which keep the
  matched route in the request context instead of the request extensions. It now asks the framework for the route.

## [0.1.2] - 2026-12-02

### Added

- `minijinja` feature (on by default): the provider registers the `breadcrumbs()` and `breadcrumbs_json_ld()` template
  functions, which render the trail of the current route with the configured style. `breadcrumbs()` accepts the
  keyword arguments `style`, `link_current` and `aria_label`. A `web` middleware (`RememberTrail`) supplies the route's
  trail to the functions. Applications that shared the trail with a middleware of their own can drop it.

## [0.1.1] - 2026-12-02

### Changed

- README states that this is a community package, not an official Laravel package, and links to the full list of OzSuite packages.

## [0.1.0] - 2026-12-02

First release. A Rust counterpart of the PHP package `diglactic/laravel-breadcrumbs`.

### Added

- `Breadcrumbs` registry: named definitions with parents (`parent`, `parent_with`) and `Params`, `generate` returns
  a `Trail` from the root to the page. Parent loops and unknown names are typed errors.
- Rendering: Bootstrap 5 and Tailwind HTML templates (`HtmlOptions`, `Style`), optional link on the current page,
  and a JSON-LD `BreadcrumbList` (`json_ld`, `json_ld_script`) with absolute URLs. Titles and URLs are escaped,
  `javascript:` and `data:` URLs are never linked, and the JSON-LD script cannot be closed early by a title.
- `laravel` feature (default): `BreadcrumbsConfig` section (`BREADCRUMBS_STYLE`, `BREADCRUMBS_LINK_CURRENT`,
  `BREADCRUMBS_ARIA_LABEL`, `BREADCRUMBS_STRICT`), `BreadcrumbsServiceProvider`, route bindings by handler or URI
  pattern (`BindsRoutes`), the `CurrentTrail` request extractor and `request.breadcrumbs()`.

### Changed compared with the PHP package

- Laravel Rust routes have no names, so breadcrumbs are bound to a route's handler or URI pattern instead of
  being named after the route.
- Definitions are synchronous. Load data in the handler and pass it as `Params` (`trail.generate(..)`), or use the
  route's parameters.
- A route without a breadcrumb renders nothing unless `BREADCRUMBS_STRICT` is set.
