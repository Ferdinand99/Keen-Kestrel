# Changelog

## [0.11.0](https://github.com/Ferdinand99/Keen-Kestrel/compare/v0.10.0...v0.11.0) (2026-12-12)


### Features

* **ui:** the Hedgerow side menu and Ferret-style pages ([#75](https://github.com/Ferdinand99/Keen-Kestrel/issues/75)) ([76c06c8](https://github.com/Ferdinand99/Keen-Kestrel/commit/76c06c829ec21a798410c1afad054b1decd13263))


### Bug Fixes

* **deps:** bump vole-kit to 0.8.2, rusqlite to 0.41 ([#68](https://github.com/Ferdinand99/Keen-Kestrel/issues/68)) ([71b4e0e](https://github.com/Ferdinand99/Keen-Kestrel/commit/71b4e0e1c814b18f0b926fb2c3d00ce176451d62))
* **deps:** move to vole-kit 0.11 and jiff 1 ([#78](https://github.com/Ferdinand99/Keen-Kestrel/issues/78)) ([a0d5e13](https://github.com/Ferdinand99/Keen-Kestrel/commit/a0d5e135d7657e9a7ae49b732c039fe1faa52fe4))
* **deps:** update lettre, url, cookie, serde_json and zstd for the RustSec advisories ([#76](https://github.com/Ferdinand99/Keen-Kestrel/issues/76)) ([b0da4e6](https://github.com/Ferdinand99/Keen-Kestrel/commit/b0da4e6549909aae25267856bb9d2aff49b971c3))

## [0.10.0](https://github.com/Ferdinand99/Keen-Kestrel/compare/v0.9.3...v0.10.0) (2026-11-07)


### Features

* **api:** add GET /api/v1/summary for dashboards ([#65](https://github.com/Ferdinand99/Keen-Kestrel/issues/65)) ([14bf277](https://github.com/Ferdinand99/Keen-Kestrel/commit/14bf27740704300f566898ccbbf5b0d446e5fd72))


### Bug Fixes

* **deps:** bump vole-kit to 0.8.1 ([#66](https://github.com/Ferdinand99/Keen-Kestrel/issues/66)) ([edc1b24](https://github.com/Ferdinand99/Keen-Kestrel/commit/edc1b24772c8972df9d045e405e5ed5732b0c153))

## [0.9.3](https://github.com/Ferdinand99/Keen-Kestrel/compare/v0.9.2...v0.9.3) (2026-11-05)


### Bug Fixes

* **deps:** move symbolic to 14.0.0-alpha.5 to drop zip 7 ([#62](https://github.com/Ferdinand99/Keen-Kestrel/issues/62)) ([7578ea5](https://github.com/Ferdinand99/Keen-Kestrel/commit/7578ea59acf53347f75f951aeef0ce3e14a349bc))
* refuse source bundles before symbolic parses them ([#59](https://github.com/Ferdinand99/Keen-Kestrel/issues/59)) ([07b8d17](https://github.com/Ferdinand99/Keen-Kestrel/commit/07b8d178d1b73698f1de1d471abdac6f3b257287))

## [0.9.2](https://github.com/Ferdinand99/Keen-Kestrel/compare/v0.9.1...v0.9.2) (2026-10-29)


### Bug Fixes

* security review backlog ([#53](https://github.com/Ferdinand99/Keen-Kestrel/issues/53)) ([98bb9ec](https://github.com/Ferdinand99/Keen-Kestrel/commit/98bb9ecf080f159021132bf62f8ca58d78b80036))
* update vole-kit to 0.8.0 ([#55](https://github.com/Ferdinand99/Keen-Kestrel/issues/55)) ([5f5fd33](https://github.com/Ferdinand99/Keen-Kestrel/commit/5f5fd33fe72154a09130ef39a3735216c799befc))

## [0.9.1](https://github.com/Ferdinand99/Keen-Kestrel/compare/v0.9.0...v0.9.1) (2026-10-29)


### Bug Fixes

* check for one active Hedgerow app channel only when a channel becomes active ([348ca7b](https://github.com/Ferdinand99/Keen-Kestrel/commit/348ca7b6646540a79832b65a0249677853a69dbb))

## [0.9.0](https://github.com/Ferdinand99/Keen-Kestrel/compare/v0.8.1...v0.9.0) (2026-10-28)


### Features

* push to the Hedgerow app through Postal Pigeon ([#48](https://github.com/Ferdinand99/Keen-Kestrel/issues/48)) ([5ac3f68](https://github.com/Ferdinand99/Keen-Kestrel/commit/5ac3f68c26479cdd6c1f4313ebf670c62612d660))

## [0.8.1](https://github.com/Ferdinand99/Keen-Kestrel/compare/v0.8.0...v0.8.1) (2026-10-27)


### Bug Fixes

* clean before scrubbing app-signal payloads and drop sensitive keys ([#45](https://github.com/Ferdinand99/Keen-Kestrel/issues/45)) ([fc36e28](https://github.com/Ferdinand99/Keen-Kestrel/commit/fc36e28be0aa20e899886abac979e47fa6f2938b))

## [0.8.0](https://github.com/Ferdinand99/Keen-Kestrel/compare/v0.7.0...v0.8.0) (2026-10-27)


### Features

* vole-kit 0.6.0 and project-bound debug-file tokens ([#44](https://github.com/Ferdinand99/Keen-Kestrel/issues/44)) ([c7628f1](https://github.com/Ferdinand99/Keen-Kestrel/commit/c7628f193aaf2e01c6c3b6d6876429a4bbf2a8b2))


### Bug Fixes

* ingest and alert hardening from the October review ([#42](https://github.com/Ferdinand99/Keen-Kestrel/issues/42)) ([7ac8fed](https://github.com/Ferdinand99/Keen-Kestrel/commit/7ac8fed281676e91e1e2ddcb302a0331799ed4e0))

## [0.7.0](https://github.com/Ferdinand99/Keen-Kestrel/compare/v0.6.2...v0.7.0) (2026-10-25)


### Features

* project groups ([#38](https://github.com/Ferdinand99/Keen-Kestrel/issues/38)) ([5450428](https://github.com/Ferdinand99/Keen-Kestrel/commit/5450428c4a35f1d15cfd99351fa6ce43386ca2bd))

## [0.6.2](https://github.com/Ferdinand99/Keen-Kestrel/compare/v0.6.1...v0.6.2) (2026-10-24)


### Bug Fixes

* **deps:** move Kestrel's own zip use to zip 9 ([b9bfbed](https://github.com/Ferdinand99/Keen-Kestrel/commit/b9bfbedf8d5a9f80fd824dfbec068ceb7de4c2a0))

## [0.6.1](https://github.com/Ferdinand99/Keen-Kestrel/compare/v0.6.0...v0.6.1) (2026-10-24)


### Bug Fixes

* **deps:** update ctutils (RUSTSEC-2026-0385), Dependabot and a weekly audit ([048c98d](https://github.com/Ferdinand99/Keen-Kestrel/commit/048c98dd3041027d0f32201fd6c8caea362aeaff))

## [0.6.0](https://github.com/Ferdinand99/Keen-Kestrel/compare/v0.5.1...v0.6.0) (2026-10-24)


### Features

* seal notification channel secrets at rest (vole-kit 0.5.0) ([#24](https://github.com/Ferdinand99/Keen-Kestrel/issues/24)) ([7061c87](https://github.com/Ferdinand99/Keen-Kestrel/commit/7061c877642500e22aae02b526ed75e900c232b4))

## [0.5.1](https://github.com/Ferdinand99/Keen-Kestrel/compare/v0.5.0...v0.5.1) (2026-10-24)


### Bug Fixes

* passkey button after in-app navigation (vole-kit 0.4.1) ([#22](https://github.com/Ferdinand99/Keen-Kestrel/issues/22)) ([5f13c98](https://github.com/Ferdinand99/Keen-Kestrel/commit/5f13c98db11b6e9db2cffdf92d01091cb5b7e203))

## [0.5.0](https://github.com/Ferdinand99/Keen-Kestrel/compare/v0.4.0...v0.5.0) (2026-10-23)


### Features

* sign in with passkeys (vole-kit 0.4) ([#20](https://github.com/Ferdinand99/Keen-Kestrel/issues/20)) ([61974f4](https://github.com/Ferdinand99/Keen-Kestrel/commit/61974f4a7dd125fdfbf67280314a7afb7c137ba5))

## [0.4.0](https://github.com/Ferdinand99/Keen-Kestrel/compare/v0.3.1...v0.4.0) (2026-10-23)


### Features

* move to vole-kit 0.3 with a version footer on signed-in pages ([#18](https://github.com/Ferdinand99/Keen-Kestrel/issues/18)) ([64ffbf1](https://github.com/Ferdinand99/Keen-Kestrel/commit/64ffbf16ee4305ef219ac3c60236fdc49df2636c))

## [0.3.1](https://github.com/Ferdinand99/Keen-Kestrel/compare/v0.3.0...v0.3.1) (2026-10-23)


### Bug Fixes

* point alerts without a link to Settings → General ([#16](https://github.com/Ferdinand99/Keen-Kestrel/issues/16)) ([c3d476a](https://github.com/Ferdinand99/Keen-Kestrel/commit/c3d476a5514047a694d8f58f827890c6cd78a935))

## [0.3.0](https://github.com/Ferdinand99/Keen-Kestrel/compare/v0.2.0...v0.3.0) (2026-10-23)


### Features

* move to vole-kit 0.2 with a General settings page ([#13](https://github.com/Ferdinand99/Keen-Kestrel/issues/13)) ([f4c4582](https://github.com/Ferdinand99/Keen-Kestrel/commit/f4c4582a3278c205546abc7fc84d3ccc93be638c))

## [0.2.0](https://github.com/Ferdinand99/Keen-Kestrel/compare/v0.1.0...v0.2.0) (2026-10-23)


### Features

* add privacy-friendly web analytics with the k.js snippet ([#9](https://github.com/Ferdinand99/Keen-Kestrel/issues/9)) ([c50bed7](https://github.com/Ferdinand99/Keen-Kestrel/commit/c50bed7b2159f9c4b298cb16bdf73d4fa5486259))
* **analytics:** app signals from KestrelKit, the App tab, signal explorer and release adoption ([#11](https://github.com/Ferdinand99/Keen-Kestrel/issues/11)) ([6f19420](https://github.com/Ferdinand99/Keen-Kestrel/commit/6f194205805519d2ad6d1af075ac388a797654be))

## 0.1.0 (2026-10-22)


### Features

* add the Kestrel skeleton on vole-kit with projects and DSN keys ([#1](https://github.com/Ferdinand99/Keen-Kestrel/issues/1)) ([b145f10](https://github.com/Ferdinand99/Keen-Kestrel/commit/b145f105cd4e7f65ee4a9d126987c98fa6dc5088))
* alerts, release health, releases and the errors API and MCP tools ([#7](https://github.com/Ferdinand99/Keen-Kestrel/issues/7)) ([c5140cc](https://github.com/Ferdinand99/Keen-Kestrel/commit/c5140cca222eb1403d0f21cba2bf7207b1af921e))
* browse and triage issues with search, live updates and retention ([#4](https://github.com/Ferdinand99/Keen-Kestrel/issues/4)) ([4aeca3c](https://github.com/Ferdinand99/Keen-Kestrel/commit/4aeca3cacb3e60f86824c3c332fec0a62eb8a0ba))
* **ingest:** receive Sentry events, normalise, group and store them ([#3](https://github.com/Ferdinand99/Keen-Kestrel/issues/3)) ([b9c0964](https://github.com/Ferdinand99/Keen-Kestrel/commit/b9c09642807dd8aaf55f5d36a0b9d9d632db5f97))
* symbolicate iOS and macOS crashes from dSYMs uploaded with sentry-cli ([#6](https://github.com/Ferdinand99/Keen-Kestrel/issues/6)) ([186b83a](https://github.com/Ferdinand99/Keen-Kestrel/commit/186b83a36ee97a65bfbeb49577fa44a33e0f385b))
