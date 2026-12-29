# Changelog

All notable changes to this project are documented here.
## [0.9.2](https://github.com/git-rhizoid/rhizoid/compare/v0.9.1...v0.9.2) - 2026-12-29

### Fixed

- a tool bump names the lock it took the old release out of on a Takes-out line ([#135](https://github.com/git-rhizoid/rhizoid/pull/135))

## [0.9.1](https://github.com/git-rhizoid/rhizoid/compare/v0.9.0...v0.9.1) - 2026-12-24

### Other

- every test's folder is its own and goes when the test ends ([#133](https://github.com/git-rhizoid/rhizoid/pull/133))

## [0.9.0](https://github.com/git-rhizoid/rhizoid/compare/v0.8.1...v0.9.0) - 2026-12-24

### Added

- a tag can be held back as a candidate; status says held and assemble --push refuses it ([#131](https://github.com/git-rhizoid/rhizoid/pull/131))

## [0.8.1](https://github.com/git-rhizoid/rhizoid/compare/v0.8.0...v0.8.1) - 2026-12-24

### Added

- check --json prints every edge a graph states, with a schema for it ([#129](https://github.com/git-rhizoid/rhizoid/pull/129))

## [0.8.0](https://github.com/git-rhizoid/rhizoid/compare/v0.7.1...v0.8.0) - 2026-12-24

### Added

- assemble --push shares the tag and every branch its list names; status says local-only ([#127](https://github.com/git-rhizoid/rhizoid/pull/127))

## [0.7.1](https://github.com/git-rhizoid/rhizoid/compare/v0.7.0...v0.7.1) - 2026-12-24

### Other

- *(follow)* write follow's conformance into rhizoid's own tests, specified in docs/slice.md ([#125](https://github.com/git-rhizoid/rhizoid/pull/125))

## [0.7.0](https://github.com/git-rhizoid/rhizoid/compare/v0.6.2...v0.7.0) - 2026-12-24

### Added

- a [[tool]] edge moves the sha256 sums pinned beside its version ([#123](https://github.com/git-rhizoid/rhizoid/pull/123))

## [0.6.2](https://github.com/git-rhizoid/rhizoid/compare/v0.6.1...v0.6.2) - 2026-12-24

### Fixed

- *(follow)* write nothing outside the repository or into .git, as follow.sh since idealkb 0.46.6 ([#120](https://github.com/git-rhizoid/rhizoid/pull/120))

## [0.6.1](https://github.com/git-rhizoid/rhizoid/compare/v0.6.0...v0.6.1) - 2026-12-24

### Fixed

- *(follow)* keep removals and the pin file inside the repository, as follow.sh since idealkb 0.46.2 ([#117](https://github.com/git-rhizoid/rhizoid/pull/117))

## [0.6.0](https://github.com/git-rhizoid/rhizoid/compare/v0.5.5...v0.6.0) - 2026-12-24

### Added

- *(bump)* a pin failing the same way again is held, not a failed round ([#113](https://github.com/git-rhizoid/rhizoid/pull/113))

## [0.5.5](https://github.com/git-rhizoid/rhizoid/compare/v0.5.4...v0.5.5) - 2026-12-24

### Fixed

- *(follow)* refuse an absolute or .. name as follow.sh does since idealkb 0.45.2 ([#111](https://github.com/git-rhizoid/rhizoid/pull/111))

## [0.5.4](https://github.com/git-rhizoid/rhizoid/compare/v0.5.3...v0.5.4) - 2026-12-24

### Fixed

- *(assemble)* a known-good entry merges its tested commit, not its branch tip ([#109](https://github.com/git-rhizoid/rhizoid/pull/109))

## [0.5.3](https://github.com/git-rhizoid/rhizoid/compare/v0.5.2...v0.5.3) - 2026-12-24

### Added

- *(bump)* a slice bump's commit names what it takes out on Takes-out lines ([#106](https://github.com/git-rhizoid/rhizoid/pull/106))

## [0.5.2](https://github.com/git-rhizoid/rhizoid/compare/v0.5.1...v0.5.2) - 2026-12-23

### Added

- *(assemble)* a list with entries = [] is its base alone ([#104](https://github.com/git-rhizoid/rhizoid/pull/104))

## [0.5.1](https://github.com/git-rhizoid/rhizoid/compare/v0.5.0...v0.5.1) - 2026-12-23

### Fixed

- *(follow)* as idealkb 0.45.1's follow.sh; the conformance pin moves to it ([#101](https://github.com/git-rhizoid/rhizoid/pull/101))

## [0.5.0](https://github.com/git-rhizoid/rhizoid/compare/v0.4.0...v0.5.0) - 2026-12-23

### Added

- *(bump)* a tool edge's copies move with its pin; update every host before a graph uses copies ([#97](https://github.com/git-rhizoid/rhizoid/pull/97))

## [0.4.0](https://github.com/git-rhizoid/rhizoid/compare/v0.3.21...v0.4.0) - 2026-12-13

### Added

- *(bump)* a [[tool]] edge's rev_key moves the commit under the tag with the version ([#93](https://github.com/git-rhizoid/rhizoid/pull/93))

### Other

- *(bump)* a device.toml's #:schema line is a line pin that lists behind and moves ([#91](https://github.com/git-rhizoid/rhizoid/pull/91))

## [0.3.21](https://github.com/git-rhizoid/rhizoid/compare/v0.3.20...v0.3.21) - 2026-12-09

### Fixed

- *(follow)* name the schema only in idealkb.toml from a GitHub source, as idealkb 0.36.2 ([#83](https://github.com/git-rhizoid/rhizoid/pull/83))

## [0.3.20](https://github.com/git-rhizoid/rhizoid/compare/v0.3.19...v0.3.20) - 2026-12-09

### Fixed

- *(follow)* the pin names the schema of the release it follows, as idealkb 0.36's follow.sh ([#80](https://github.com/git-rhizoid/rhizoid/pull/80))

## [0.3.19]


### Bug Fixes
- Status asks origin and the named releases source, not only the clone's own refs ([#17](https://github.com/git-rhizoid/rhizoid/pull/17)) ([5384f37])
- Send-back drafts: numbered past versions sent, replaced safely on a re-run ([#19](https://github.com/git-rhizoid/rhizoid/pull/19)) ([d485f9b])
- A tool names what its gate may change, committed with the pin ([#23](https://github.com/git-rhizoid/rhizoid/pull/23)) ([f99d220])
- An integration cutting tracks its releases source, and update pushes nothing for it ([#31](https://github.com/git-rhizoid/rhizoid/pull/31)) ([3a7ad52])
- A tool pin's key may have quoted parts, as a Cargo [patch."URL"] entry does ([#33](https://github.com/git-rhizoid/rhizoid/pull/33)) ([bd9e9ff])
- A tag origin moved is a tag-origin finding; a failed git call always says why ([#36](https://github.com/git-rhizoid/rhizoid/pull/36)) ([8963ccc])
- Follow lays a base in the folder its root tad.toml names, its pin at the root ([#61](https://github.com/git-rhizoid/rhizoid/pull/61)) ([f2394fa])
- **use-tag:** Give Cargo.lock back as use-worktree found it, so cargo --locked passes ([#75](https://github.com/git-rhizoid/rhizoid/pull/75)) ([10a6d8e])


### CI/CD
- Release as git tags and GitHub releases, not through crates.io ([#8](https://github.com/git-rhizoid/rhizoid/pull/8)) ([f00a451])


### Features
- Implement the boundary layer (manifest, CLI, ports) as a two-crate workspace ([#1](https://github.com/git-rhizoid/rhizoid/pull/1)) ([5f39def])
- Rhizoid status reads every edge of a repository graph, and agrees with graph-drift.sh ([#7](https://github.com/git-rhizoid/rhizoid/pull/7)) ([39845af])
- Rhizoid assemble merges a named list of branches onto its base and tags it ([#12](https://github.com/git-rhizoid/rhizoid/pull/12)) ([3e9efcb])
- Rhizoid status reads integration edges; assemble ends worktrees, reuses unchanged tags, stays general ([#13](https://github.com/git-rhizoid/rhizoid/pull/13)) **[BREAKING]** ([bc3928d])
- Rhizoid send-back makes a branch a series version for its upstream ([#15](https://github.com/git-rhizoid/rhizoid/pull/15)) ([d7158a9])
- Rhizoid bump keeps every pin in one place and bumps tool pins on branches ([#22](https://github.com/git-rhizoid/rhizoid/pull/22)) ([de65654])
- Rhizoid follow lays a slice exactly as idealkb's follow.sh does ([#25](https://github.com/git-rhizoid/rhizoid/pull/25)) ([2daaf9a])
- Bump now moves slice pins through follow, on a branch, gated ([#27](https://github.com/git-rhizoid/rhizoid/pull/27)) ([7356a99])
- Rhizcut takes and keeps cuttings, recorded in the graph ([#29](https://github.com/git-rhizoid/rhizoid/pull/29)) **[BREAKING]** ([788dbd4])
- Cuttings release RELEASE-cut.N tags that bump pins, ordered by release then N ([#35](https://github.com/git-rhizoid/rhizoid/pull/35)) ([7358c36])
- Status reads a slice follower's own files as declared: a reason in [why] is current ([#38](https://github.com/git-rhizoid/rhizoid/pull/38)) ([5e0c0ae])
- Each pin's one mover is named on its edge (moved_by); bump now moves only its own ([#39](https://github.com/git-rhizoid/rhizoid/pull/39)) ([c29438b])
- One pin, one place: status names a second copy of a pin's tag name; bump refuses it ([#41](https://github.com/git-rhizoid/rhizoid/pull/41)) ([efc5331])
- Bump now --land lands each bump through the follower's checks; an hourly user timer runs it ([#43](https://github.com/git-rhizoid/rhizoid/pull/43)) ([8cbafb6])
- Pin-copies skips the files a follower marks rhizoid-records in its .gitattributes ([#45](https://github.com/git-rhizoid/rhizoid/pull/45)) ([51b7750])
- The graph covers a pin table whole; bump now ends 0 past a standing refusal ([#47](https://github.com/git-rhizoid/rhizoid/pull/47)) ([b0c2eea])
- A bump whose gate failed is a draft pull request; a newer release's replaces it ([#51](https://github.com/git-rhizoid/rhizoid/pull/51)) ([38dc88b])
- Bump keeps a failed gate's whole output: all in the report, head and tail in the draft ([#53](https://github.com/git-rhizoid/rhizoid/pull/53)) ([b2496f8])
- A [[reference]] edge keeps a source as it was at a build, checked by its exact commit ([#57](https://github.com/git-rhizoid/rhizoid/pull/57)) ([61bc26e])
- **cutting:** A release named by its date (2026-12-07) is cut and ordered as its numbers ([#67](https://github.com/git-rhizoid/rhizoid/pull/67)) ([e798cb5])
- **use-worktree:** A consumer builds against a cutting's worktree by a local Cargo [patch] ([#68](https://github.com/git-rhizoid/rhizoid/pull/68)) ([075a1b6])
- **schema:** The graph and list files name schemas generated from rhizoid's types ([#77](https://github.com/git-rhizoid/rhizoid/pull/77)) ([60529b7])


### Miscellaneous
- Release v0.1.0 ([#9](https://github.com/git-rhizoid/rhizoid/pull/9)) ([928f8e1])
- Release v0.1.1 ([#10](https://github.com/git-rhizoid/rhizoid/pull/10)) ([dbe7a85])
- Release v0.2.0 ([#14](https://github.com/git-rhizoid/rhizoid/pull/14)) ([eb0d679])
- Release v0.2.1 ([#16](https://github.com/git-rhizoid/rhizoid/pull/16)) ([3898cbe])
- Release v0.2.2 ([#18](https://github.com/git-rhizoid/rhizoid/pull/18)) ([a577486])
- Release v0.2.3 ([#21](https://github.com/git-rhizoid/rhizoid/pull/21)) ([bb2322b])
- Release v0.2.4 ([#24](https://github.com/git-rhizoid/rhizoid/pull/24)) ([514d7e7])
- Release v0.2.5 ([#26](https://github.com/git-rhizoid/rhizoid/pull/26)) ([606c795])
- Release v0.2.6 ([#28](https://github.com/git-rhizoid/rhizoid/pull/28)) ([9295128])
- Release v0.3.0 ([#30](https://github.com/git-rhizoid/rhizoid/pull/30)) ([d99ddaa])
- Release v0.3.1 ([#32](https://github.com/git-rhizoid/rhizoid/pull/32)) ([65721b8])
- Release v0.3.2 ([#34](https://github.com/git-rhizoid/rhizoid/pull/34)) ([49e671c])
- Release v0.3.3 ([#37](https://github.com/git-rhizoid/rhizoid/pull/37)) ([5420860])
- Release v0.3.4 ([#40](https://github.com/git-rhizoid/rhizoid/pull/40)) ([304411e])
- Release v0.3.5 ([#42](https://github.com/git-rhizoid/rhizoid/pull/42)) ([1bf27f2])
- Release v0.3.6 ([#44](https://github.com/git-rhizoid/rhizoid/pull/44)) ([c8ef70f])
- Release v0.3.7 ([#46](https://github.com/git-rhizoid/rhizoid/pull/46)) ([87dcca7])
- Release v0.3.8 ([#48](https://github.com/git-rhizoid/rhizoid/pull/48)) ([d54d49e])
- Release v0.3.9 ([#50](https://github.com/git-rhizoid/rhizoid/pull/50)) ([e6fef90])
- Release v0.3.10 ([#52](https://github.com/git-rhizoid/rhizoid/pull/52)) ([7ab5a60])
- Release v0.3.11 ([#54](https://github.com/git-rhizoid/rhizoid/pull/54)) ([3bcbb18])
- Release v0.3.12 ([#56](https://github.com/git-rhizoid/rhizoid/pull/56)) ([0984df4])
- Release v0.3.13 ([#58](https://github.com/git-rhizoid/rhizoid/pull/58)) ([12fac4b])
- Release v0.3.14 ([#63](https://github.com/git-rhizoid/rhizoid/pull/63)) ([2238add])
- Release v0.3.15 ([#64](https://github.com/git-rhizoid/rhizoid/pull/64)) ([cb33a9d])
- Release v0.3.16 ([#66](https://github.com/git-rhizoid/rhizoid/pull/66)) ([2d489c3])
- Release v0.3.17 ([#71](https://github.com/git-rhizoid/rhizoid/pull/71)) ([dcfa2f7])
- Release v0.3.18 ([#76](https://github.com/git-rhizoid/rhizoid/pull/76)) ([2d51c19])



## [0.3.18]


### Bug Fixes
- Status asks origin and the named releases source, not only the clone's own refs ([#17](https://github.com/git-rhizoid/rhizoid/pull/17)) ([5384f37])
- Send-back drafts: numbered past versions sent, replaced safely on a re-run ([#19](https://github.com/git-rhizoid/rhizoid/pull/19)) ([d485f9b])
- A tool names what its gate may change, committed with the pin ([#23](https://github.com/git-rhizoid/rhizoid/pull/23)) ([f99d220])
- An integration cutting tracks its releases source, and update pushes nothing for it ([#31](https://github.com/git-rhizoid/rhizoid/pull/31)) ([3a7ad52])
- A tool pin's key may have quoted parts, as a Cargo [patch."URL"] entry does ([#33](https://github.com/git-rhizoid/rhizoid/pull/33)) ([bd9e9ff])
- A tag origin moved is a tag-origin finding; a failed git call always says why ([#36](https://github.com/git-rhizoid/rhizoid/pull/36)) ([8963ccc])
- Follow lays a base in the folder its root tad.toml names, its pin at the root ([#61](https://github.com/git-rhizoid/rhizoid/pull/61)) ([f2394fa])
- **use-tag:** Give Cargo.lock back as use-worktree found it, so cargo --locked passes ([#75](https://github.com/git-rhizoid/rhizoid/pull/75)) ([10a6d8e])


### CI/CD
- Release as git tags and GitHub releases, not through crates.io ([#8](https://github.com/git-rhizoid/rhizoid/pull/8)) ([f00a451])


### Features
- Implement the boundary layer (manifest, CLI, ports) as a two-crate workspace ([#1](https://github.com/git-rhizoid/rhizoid/pull/1)) ([5f39def])
- Rhizoid status reads every edge of a repository graph, and agrees with graph-drift.sh ([#7](https://github.com/git-rhizoid/rhizoid/pull/7)) ([39845af])
- Rhizoid assemble merges a named list of branches onto its base and tags it ([#12](https://github.com/git-rhizoid/rhizoid/pull/12)) ([3e9efcb])
- Rhizoid status reads integration edges; assemble ends worktrees, reuses unchanged tags, stays general ([#13](https://github.com/git-rhizoid/rhizoid/pull/13)) **[BREAKING]** ([bc3928d])
- Rhizoid send-back makes a branch a series version for its upstream ([#15](https://github.com/git-rhizoid/rhizoid/pull/15)) ([d7158a9])
- Rhizoid bump keeps every pin in one place and bumps tool pins on branches ([#22](https://github.com/git-rhizoid/rhizoid/pull/22)) ([de65654])
- Rhizoid follow lays a slice exactly as idealkb's follow.sh does ([#25](https://github.com/git-rhizoid/rhizoid/pull/25)) ([2daaf9a])
- Bump now moves slice pins through follow, on a branch, gated ([#27](https://github.com/git-rhizoid/rhizoid/pull/27)) ([7356a99])
- Rhizcut takes and keeps cuttings, recorded in the graph ([#29](https://github.com/git-rhizoid/rhizoid/pull/29)) **[BREAKING]** ([788dbd4])
- Cuttings release RELEASE-cut.N tags that bump pins, ordered by release then N ([#35](https://github.com/git-rhizoid/rhizoid/pull/35)) ([7358c36])
- Status reads a slice follower's own files as declared: a reason in [why] is current ([#38](https://github.com/git-rhizoid/rhizoid/pull/38)) ([5e0c0ae])
- Each pin's one mover is named on its edge (moved_by); bump now moves only its own ([#39](https://github.com/git-rhizoid/rhizoid/pull/39)) ([c29438b])
- One pin, one place: status names a second copy of a pin's tag name; bump refuses it ([#41](https://github.com/git-rhizoid/rhizoid/pull/41)) ([efc5331])
- Bump now --land lands each bump through the follower's checks; an hourly user timer runs it ([#43](https://github.com/git-rhizoid/rhizoid/pull/43)) ([8cbafb6])
- Pin-copies skips the files a follower marks rhizoid-records in its .gitattributes ([#45](https://github.com/git-rhizoid/rhizoid/pull/45)) ([51b7750])
- The graph covers a pin table whole; bump now ends 0 past a standing refusal ([#47](https://github.com/git-rhizoid/rhizoid/pull/47)) ([b0c2eea])
- A bump whose gate failed is a draft pull request; a newer release's replaces it ([#51](https://github.com/git-rhizoid/rhizoid/pull/51)) ([38dc88b])
- Bump keeps a failed gate's whole output: all in the report, head and tail in the draft ([#53](https://github.com/git-rhizoid/rhizoid/pull/53)) ([b2496f8])
- A [[reference]] edge keeps a source as it was at a build, checked by its exact commit ([#57](https://github.com/git-rhizoid/rhizoid/pull/57)) ([61bc26e])
- **cutting:** A release named by its date (2026-12-07) is cut and ordered as its numbers ([#67](https://github.com/git-rhizoid/rhizoid/pull/67)) ([e798cb5])
- **use-worktree:** A consumer builds against a cutting's worktree by a local Cargo [patch] ([#68](https://github.com/git-rhizoid/rhizoid/pull/68)) ([075a1b6])


### Miscellaneous
- Release v0.1.0 ([#9](https://github.com/git-rhizoid/rhizoid/pull/9)) ([928f8e1])
- Release v0.1.1 ([#10](https://github.com/git-rhizoid/rhizoid/pull/10)) ([dbe7a85])
- Release v0.2.0 ([#14](https://github.com/git-rhizoid/rhizoid/pull/14)) ([eb0d679])
- Release v0.2.1 ([#16](https://github.com/git-rhizoid/rhizoid/pull/16)) ([3898cbe])
- Release v0.2.2 ([#18](https://github.com/git-rhizoid/rhizoid/pull/18)) ([a577486])
- Release v0.2.3 ([#21](https://github.com/git-rhizoid/rhizoid/pull/21)) ([bb2322b])
- Release v0.2.4 ([#24](https://github.com/git-rhizoid/rhizoid/pull/24)) ([514d7e7])
- Release v0.2.5 ([#26](https://github.com/git-rhizoid/rhizoid/pull/26)) ([606c795])
- Release v0.2.6 ([#28](https://github.com/git-rhizoid/rhizoid/pull/28)) ([9295128])
- Release v0.3.0 ([#30](https://github.com/git-rhizoid/rhizoid/pull/30)) ([d99ddaa])
- Release v0.3.1 ([#32](https://github.com/git-rhizoid/rhizoid/pull/32)) ([65721b8])
- Release v0.3.2 ([#34](https://github.com/git-rhizoid/rhizoid/pull/34)) ([49e671c])
- Release v0.3.3 ([#37](https://github.com/git-rhizoid/rhizoid/pull/37)) ([5420860])
- Release v0.3.4 ([#40](https://github.com/git-rhizoid/rhizoid/pull/40)) ([304411e])
- Release v0.3.5 ([#42](https://github.com/git-rhizoid/rhizoid/pull/42)) ([1bf27f2])
- Release v0.3.6 ([#44](https://github.com/git-rhizoid/rhizoid/pull/44)) ([c8ef70f])
- Release v0.3.7 ([#46](https://github.com/git-rhizoid/rhizoid/pull/46)) ([87dcca7])
- Release v0.3.8 ([#48](https://github.com/git-rhizoid/rhizoid/pull/48)) ([d54d49e])
- Release v0.3.9 ([#50](https://github.com/git-rhizoid/rhizoid/pull/50)) ([e6fef90])
- Release v0.3.10 ([#52](https://github.com/git-rhizoid/rhizoid/pull/52)) ([7ab5a60])
- Release v0.3.11 ([#54](https://github.com/git-rhizoid/rhizoid/pull/54)) ([3bcbb18])
- Release v0.3.12 ([#56](https://github.com/git-rhizoid/rhizoid/pull/56)) ([0984df4])
- Release v0.3.13 ([#58](https://github.com/git-rhizoid/rhizoid/pull/58)) ([12fac4b])
- Release v0.3.14 ([#63](https://github.com/git-rhizoid/rhizoid/pull/63)) ([2238add])
- Release v0.3.15 ([#64](https://github.com/git-rhizoid/rhizoid/pull/64)) ([cb33a9d])
- Release v0.3.16 ([#66](https://github.com/git-rhizoid/rhizoid/pull/66)) ([2d489c3])
- Release v0.3.17 ([#71](https://github.com/git-rhizoid/rhizoid/pull/71)) ([dcfa2f7])



## [0.3.17]


### Bug Fixes
- Status asks origin and the named releases source, not only the clone's own refs ([#17](https://github.com/git-rhizoid/rhizoid/pull/17)) ([5384f37])
- Send-back drafts: numbered past versions sent, replaced safely on a re-run ([#19](https://github.com/git-rhizoid/rhizoid/pull/19)) ([d485f9b])
- A tool names what its gate may change, committed with the pin ([#23](https://github.com/git-rhizoid/rhizoid/pull/23)) ([f99d220])
- An integration cutting tracks its releases source, and update pushes nothing for it ([#31](https://github.com/git-rhizoid/rhizoid/pull/31)) ([3a7ad52])
- A tool pin's key may have quoted parts, as a Cargo [patch."URL"] entry does ([#33](https://github.com/git-rhizoid/rhizoid/pull/33)) ([bd9e9ff])
- A tag origin moved is a tag-origin finding; a failed git call always says why ([#36](https://github.com/git-rhizoid/rhizoid/pull/36)) ([8963ccc])
- Follow lays a base in the folder its root tad.toml names, its pin at the root ([#61](https://github.com/git-rhizoid/rhizoid/pull/61)) ([f2394fa])


### CI/CD
- Release as git tags and GitHub releases, not through crates.io ([#8](https://github.com/git-rhizoid/rhizoid/pull/8)) ([f00a451])


### Features
- Implement the boundary layer (manifest, CLI, ports) as a two-crate workspace ([#1](https://github.com/git-rhizoid/rhizoid/pull/1)) ([5f39def])
- Rhizoid status reads every edge of a repository graph, and agrees with graph-drift.sh ([#7](https://github.com/git-rhizoid/rhizoid/pull/7)) ([39845af])
- Rhizoid assemble merges a named list of branches onto its base and tags it ([#12](https://github.com/git-rhizoid/rhizoid/pull/12)) ([3e9efcb])
- Rhizoid status reads integration edges; assemble ends worktrees, reuses unchanged tags, stays general ([#13](https://github.com/git-rhizoid/rhizoid/pull/13)) **[BREAKING]** ([bc3928d])
- Rhizoid send-back makes a branch a series version for its upstream ([#15](https://github.com/git-rhizoid/rhizoid/pull/15)) ([d7158a9])
- Rhizoid bump keeps every pin in one place and bumps tool pins on branches ([#22](https://github.com/git-rhizoid/rhizoid/pull/22)) ([de65654])
- Rhizoid follow lays a slice exactly as idealkb's follow.sh does ([#25](https://github.com/git-rhizoid/rhizoid/pull/25)) ([2daaf9a])
- Bump now moves slice pins through follow, on a branch, gated ([#27](https://github.com/git-rhizoid/rhizoid/pull/27)) ([7356a99])
- Rhizcut takes and keeps cuttings, recorded in the graph ([#29](https://github.com/git-rhizoid/rhizoid/pull/29)) **[BREAKING]** ([788dbd4])
- Cuttings release RELEASE-cut.N tags that bump pins, ordered by release then N ([#35](https://github.com/git-rhizoid/rhizoid/pull/35)) ([7358c36])
- Status reads a slice follower's own files as declared: a reason in [why] is current ([#38](https://github.com/git-rhizoid/rhizoid/pull/38)) ([5e0c0ae])
- Each pin's one mover is named on its edge (moved_by); bump now moves only its own ([#39](https://github.com/git-rhizoid/rhizoid/pull/39)) ([c29438b])
- One pin, one place: status names a second copy of a pin's tag name; bump refuses it ([#41](https://github.com/git-rhizoid/rhizoid/pull/41)) ([efc5331])
- Bump now --land lands each bump through the follower's checks; an hourly user timer runs it ([#43](https://github.com/git-rhizoid/rhizoid/pull/43)) ([8cbafb6])
- Pin-copies skips the files a follower marks rhizoid-records in its .gitattributes ([#45](https://github.com/git-rhizoid/rhizoid/pull/45)) ([51b7750])
- The graph covers a pin table whole; bump now ends 0 past a standing refusal ([#47](https://github.com/git-rhizoid/rhizoid/pull/47)) ([b0c2eea])
- A bump whose gate failed is a draft pull request; a newer release's replaces it ([#51](https://github.com/git-rhizoid/rhizoid/pull/51)) ([38dc88b])
- Bump keeps a failed gate's whole output: all in the report, head and tail in the draft ([#53](https://github.com/git-rhizoid/rhizoid/pull/53)) ([b2496f8])
- A [[reference]] edge keeps a source as it was at a build, checked by its exact commit ([#57](https://github.com/git-rhizoid/rhizoid/pull/57)) ([61bc26e])
- **cutting:** A release named by its date (2026-12-07) is cut and ordered as its numbers ([#67](https://github.com/git-rhizoid/rhizoid/pull/67)) ([e798cb5])
- **use-worktree:** A consumer builds against a cutting's worktree by a local Cargo [patch] ([#68](https://github.com/git-rhizoid/rhizoid/pull/68)) ([075a1b6])


### Miscellaneous
- Release v0.1.0 ([#9](https://github.com/git-rhizoid/rhizoid/pull/9)) ([928f8e1])
- Release v0.1.1 ([#10](https://github.com/git-rhizoid/rhizoid/pull/10)) ([dbe7a85])
- Release v0.2.0 ([#14](https://github.com/git-rhizoid/rhizoid/pull/14)) ([eb0d679])
- Release v0.2.1 ([#16](https://github.com/git-rhizoid/rhizoid/pull/16)) ([3898cbe])
- Release v0.2.2 ([#18](https://github.com/git-rhizoid/rhizoid/pull/18)) ([a577486])
- Release v0.2.3 ([#21](https://github.com/git-rhizoid/rhizoid/pull/21)) ([bb2322b])
- Release v0.2.4 ([#24](https://github.com/git-rhizoid/rhizoid/pull/24)) ([514d7e7])
- Release v0.2.5 ([#26](https://github.com/git-rhizoid/rhizoid/pull/26)) ([606c795])
- Release v0.2.6 ([#28](https://github.com/git-rhizoid/rhizoid/pull/28)) ([9295128])
- Release v0.3.0 ([#30](https://github.com/git-rhizoid/rhizoid/pull/30)) ([d99ddaa])
- Release v0.3.1 ([#32](https://github.com/git-rhizoid/rhizoid/pull/32)) ([65721b8])
- Release v0.3.2 ([#34](https://github.com/git-rhizoid/rhizoid/pull/34)) ([49e671c])
- Release v0.3.3 ([#37](https://github.com/git-rhizoid/rhizoid/pull/37)) ([5420860])
- Release v0.3.4 ([#40](https://github.com/git-rhizoid/rhizoid/pull/40)) ([304411e])
- Release v0.3.5 ([#42](https://github.com/git-rhizoid/rhizoid/pull/42)) ([1bf27f2])
- Release v0.3.6 ([#44](https://github.com/git-rhizoid/rhizoid/pull/44)) ([c8ef70f])
- Release v0.3.7 ([#46](https://github.com/git-rhizoid/rhizoid/pull/46)) ([87dcca7])
- Release v0.3.8 ([#48](https://github.com/git-rhizoid/rhizoid/pull/48)) ([d54d49e])
- Release v0.3.9 ([#50](https://github.com/git-rhizoid/rhizoid/pull/50)) ([e6fef90])
- Release v0.3.10 ([#52](https://github.com/git-rhizoid/rhizoid/pull/52)) ([7ab5a60])
- Release v0.3.11 ([#54](https://github.com/git-rhizoid/rhizoid/pull/54)) ([3bcbb18])
- Release v0.3.12 ([#56](https://github.com/git-rhizoid/rhizoid/pull/56)) ([0984df4])
- Release v0.3.13 ([#58](https://github.com/git-rhizoid/rhizoid/pull/58)) ([12fac4b])
- Release v0.3.14 ([#63](https://github.com/git-rhizoid/rhizoid/pull/63)) ([2238add])
- Release v0.3.15 ([#64](https://github.com/git-rhizoid/rhizoid/pull/64)) ([cb33a9d])
- Release v0.3.16 ([#66](https://github.com/git-rhizoid/rhizoid/pull/66)) ([2d489c3])



## [0.3.16]


### Bug Fixes
- Status asks origin and the named releases source, not only the clone's own refs ([#17](https://github.com/git-rhizoid/rhizoid/pull/17)) ([5384f37])
- Send-back drafts: numbered past versions sent, replaced safely on a re-run ([#19](https://github.com/git-rhizoid/rhizoid/pull/19)) ([d485f9b])
- A tool names what its gate may change, committed with the pin ([#23](https://github.com/git-rhizoid/rhizoid/pull/23)) ([f99d220])
- An integration cutting tracks its releases source, and update pushes nothing for it ([#31](https://github.com/git-rhizoid/rhizoid/pull/31)) ([3a7ad52])
- A tool pin's key may have quoted parts, as a Cargo [patch."URL"] entry does ([#33](https://github.com/git-rhizoid/rhizoid/pull/33)) ([bd9e9ff])
- A tag origin moved is a tag-origin finding; a failed git call always says why ([#36](https://github.com/git-rhizoid/rhizoid/pull/36)) ([8963ccc])
- Follow lays a base in the folder its root tad.toml names, its pin at the root ([#61](https://github.com/git-rhizoid/rhizoid/pull/61)) ([f2394fa])


### CI/CD
- Release as git tags and GitHub releases, not through crates.io ([#8](https://github.com/git-rhizoid/rhizoid/pull/8)) ([f00a451])


### Features
- Implement the boundary layer (manifest, CLI, ports) as a two-crate workspace ([#1](https://github.com/git-rhizoid/rhizoid/pull/1)) ([5f39def])
- Rhizoid status reads every edge of a repository graph, and agrees with graph-drift.sh ([#7](https://github.com/git-rhizoid/rhizoid/pull/7)) ([39845af])
- Rhizoid assemble merges a named list of branches onto its base and tags it ([#12](https://github.com/git-rhizoid/rhizoid/pull/12)) ([3e9efcb])
- Rhizoid status reads integration edges; assemble ends worktrees, reuses unchanged tags, stays general ([#13](https://github.com/git-rhizoid/rhizoid/pull/13)) **[BREAKING]** ([bc3928d])
- Rhizoid send-back makes a branch a series version for its upstream ([#15](https://github.com/git-rhizoid/rhizoid/pull/15)) ([d7158a9])
- Rhizoid bump keeps every pin in one place and bumps tool pins on branches ([#22](https://github.com/git-rhizoid/rhizoid/pull/22)) ([de65654])
- Rhizoid follow lays a slice exactly as idealkb's follow.sh does ([#25](https://github.com/git-rhizoid/rhizoid/pull/25)) ([2daaf9a])
- Bump now moves slice pins through follow, on a branch, gated ([#27](https://github.com/git-rhizoid/rhizoid/pull/27)) ([7356a99])
- Rhizcut takes and keeps cuttings, recorded in the graph ([#29](https://github.com/git-rhizoid/rhizoid/pull/29)) **[BREAKING]** ([788dbd4])
- Cuttings release RELEASE-cut.N tags that bump pins, ordered by release then N ([#35](https://github.com/git-rhizoid/rhizoid/pull/35)) ([7358c36])
- Status reads a slice follower's own files as declared: a reason in [why] is current ([#38](https://github.com/git-rhizoid/rhizoid/pull/38)) ([5e0c0ae])
- Each pin's one mover is named on its edge (moved_by); bump now moves only its own ([#39](https://github.com/git-rhizoid/rhizoid/pull/39)) ([c29438b])
- One pin, one place: status names a second copy of a pin's tag name; bump refuses it ([#41](https://github.com/git-rhizoid/rhizoid/pull/41)) ([efc5331])
- Bump now --land lands each bump through the follower's checks; an hourly user timer runs it ([#43](https://github.com/git-rhizoid/rhizoid/pull/43)) ([8cbafb6])
- Pin-copies skips the files a follower marks rhizoid-records in its .gitattributes ([#45](https://github.com/git-rhizoid/rhizoid/pull/45)) ([51b7750])
- The graph covers a pin table whole; bump now ends 0 past a standing refusal ([#47](https://github.com/git-rhizoid/rhizoid/pull/47)) ([b0c2eea])
- A bump whose gate failed is a draft pull request; a newer release's replaces it ([#51](https://github.com/git-rhizoid/rhizoid/pull/51)) ([38dc88b])
- Bump keeps a failed gate's whole output: all in the report, head and tail in the draft ([#53](https://github.com/git-rhizoid/rhizoid/pull/53)) ([b2496f8])
- A [[reference]] edge keeps a source as it was at a build, checked by its exact commit ([#57](https://github.com/git-rhizoid/rhizoid/pull/57)) ([61bc26e])
- **cutting:** A release named by its date (2026-12-07) is cut and ordered as its numbers ([#67](https://github.com/git-rhizoid/rhizoid/pull/67)) ([e798cb5])


### Miscellaneous
- Release v0.1.0 ([#9](https://github.com/git-rhizoid/rhizoid/pull/9)) ([928f8e1])
- Release v0.1.1 ([#10](https://github.com/git-rhizoid/rhizoid/pull/10)) ([dbe7a85])
- Release v0.2.0 ([#14](https://github.com/git-rhizoid/rhizoid/pull/14)) ([eb0d679])
- Release v0.2.1 ([#16](https://github.com/git-rhizoid/rhizoid/pull/16)) ([3898cbe])
- Release v0.2.2 ([#18](https://github.com/git-rhizoid/rhizoid/pull/18)) ([a577486])
- Release v0.2.3 ([#21](https://github.com/git-rhizoid/rhizoid/pull/21)) ([bb2322b])
- Release v0.2.4 ([#24](https://github.com/git-rhizoid/rhizoid/pull/24)) ([514d7e7])
- Release v0.2.5 ([#26](https://github.com/git-rhizoid/rhizoid/pull/26)) ([606c795])
- Release v0.2.6 ([#28](https://github.com/git-rhizoid/rhizoid/pull/28)) ([9295128])
- Release v0.3.0 ([#30](https://github.com/git-rhizoid/rhizoid/pull/30)) ([d99ddaa])
- Release v0.3.1 ([#32](https://github.com/git-rhizoid/rhizoid/pull/32)) ([65721b8])
- Release v0.3.2 ([#34](https://github.com/git-rhizoid/rhizoid/pull/34)) ([49e671c])
- Release v0.3.3 ([#37](https://github.com/git-rhizoid/rhizoid/pull/37)) ([5420860])
- Release v0.3.4 ([#40](https://github.com/git-rhizoid/rhizoid/pull/40)) ([304411e])
- Release v0.3.5 ([#42](https://github.com/git-rhizoid/rhizoid/pull/42)) ([1bf27f2])
- Release v0.3.6 ([#44](https://github.com/git-rhizoid/rhizoid/pull/44)) ([c8ef70f])
- Release v0.3.7 ([#46](https://github.com/git-rhizoid/rhizoid/pull/46)) ([87dcca7])
- Release v0.3.8 ([#48](https://github.com/git-rhizoid/rhizoid/pull/48)) ([d54d49e])
- Release v0.3.9 ([#50](https://github.com/git-rhizoid/rhizoid/pull/50)) ([e6fef90])
- Release v0.3.10 ([#52](https://github.com/git-rhizoid/rhizoid/pull/52)) ([7ab5a60])
- Release v0.3.11 ([#54](https://github.com/git-rhizoid/rhizoid/pull/54)) ([3bcbb18])
- Release v0.3.12 ([#56](https://github.com/git-rhizoid/rhizoid/pull/56)) ([0984df4])
- Release v0.3.13 ([#58](https://github.com/git-rhizoid/rhizoid/pull/58)) ([12fac4b])
- Release v0.3.14 ([#63](https://github.com/git-rhizoid/rhizoid/pull/63)) ([2238add])
- Release v0.3.15 ([#64](https://github.com/git-rhizoid/rhizoid/pull/64)) ([cb33a9d])



## [0.3.15]


### Bug Fixes
- Status asks origin and the named releases source, not only the clone's own refs ([#17](https://github.com/git-rhizoid/rhizoid/pull/17)) ([5384f37])
- Send-back drafts: numbered past versions sent, replaced safely on a re-run ([#19](https://github.com/git-rhizoid/rhizoid/pull/19)) ([d485f9b])
- A tool names what its gate may change, committed with the pin ([#23](https://github.com/git-rhizoid/rhizoid/pull/23)) ([f99d220])
- An integration cutting tracks its releases source, and update pushes nothing for it ([#31](https://github.com/git-rhizoid/rhizoid/pull/31)) ([3a7ad52])
- A tool pin's key may have quoted parts, as a Cargo [patch."URL"] entry does ([#33](https://github.com/git-rhizoid/rhizoid/pull/33)) ([bd9e9ff])
- A tag origin moved is a tag-origin finding; a failed git call always says why ([#36](https://github.com/git-rhizoid/rhizoid/pull/36)) ([8963ccc])
- Follow lays a base in the folder its root tad.toml names, its pin at the root ([#61](https://github.com/git-rhizoid/rhizoid/pull/61)) ([f2394fa])


### CI/CD
- Release as git tags and GitHub releases, not through crates.io ([#8](https://github.com/git-rhizoid/rhizoid/pull/8)) ([f00a451])


### Features
- Implement the boundary layer (manifest, CLI, ports) as a two-crate workspace ([#1](https://github.com/git-rhizoid/rhizoid/pull/1)) ([5f39def])
- Rhizoid status reads every edge of a repository graph, and agrees with graph-drift.sh ([#7](https://github.com/git-rhizoid/rhizoid/pull/7)) ([39845af])
- Rhizoid assemble merges a named list of branches onto its base and tags it ([#12](https://github.com/git-rhizoid/rhizoid/pull/12)) ([3e9efcb])
- Rhizoid status reads integration edges; assemble ends worktrees, reuses unchanged tags, stays general ([#13](https://github.com/git-rhizoid/rhizoid/pull/13)) **[BREAKING]** ([bc3928d])
- Rhizoid send-back makes a branch a series version for its upstream ([#15](https://github.com/git-rhizoid/rhizoid/pull/15)) ([d7158a9])
- Rhizoid bump keeps every pin in one place and bumps tool pins on branches ([#22](https://github.com/git-rhizoid/rhizoid/pull/22)) ([de65654])
- Rhizoid follow lays a slice exactly as idealkb's follow.sh does ([#25](https://github.com/git-rhizoid/rhizoid/pull/25)) ([2daaf9a])
- Bump now moves slice pins through follow, on a branch, gated ([#27](https://github.com/git-rhizoid/rhizoid/pull/27)) ([7356a99])
- Rhizcut takes and keeps cuttings, recorded in the graph ([#29](https://github.com/git-rhizoid/rhizoid/pull/29)) **[BREAKING]** ([788dbd4])
- Cuttings release RELEASE-cut.N tags that bump pins, ordered by release then N ([#35](https://github.com/git-rhizoid/rhizoid/pull/35)) ([7358c36])
- Status reads a slice follower's own files as declared: a reason in [why] is current ([#38](https://github.com/git-rhizoid/rhizoid/pull/38)) ([5e0c0ae])
- Each pin's one mover is named on its edge (moved_by); bump now moves only its own ([#39](https://github.com/git-rhizoid/rhizoid/pull/39)) ([c29438b])
- One pin, one place: status names a second copy of a pin's tag name; bump refuses it ([#41](https://github.com/git-rhizoid/rhizoid/pull/41)) ([efc5331])
- Bump now --land lands each bump through the follower's checks; an hourly user timer runs it ([#43](https://github.com/git-rhizoid/rhizoid/pull/43)) ([8cbafb6])
- Pin-copies skips the files a follower marks rhizoid-records in its .gitattributes ([#45](https://github.com/git-rhizoid/rhizoid/pull/45)) ([51b7750])
- The graph covers a pin table whole; bump now ends 0 past a standing refusal ([#47](https://github.com/git-rhizoid/rhizoid/pull/47)) ([b0c2eea])
- A bump whose gate failed is a draft pull request; a newer release's replaces it ([#51](https://github.com/git-rhizoid/rhizoid/pull/51)) ([38dc88b])
- Bump keeps a failed gate's whole output: all in the report, head and tail in the draft ([#53](https://github.com/git-rhizoid/rhizoid/pull/53)) ([b2496f8])
- A [[reference]] edge keeps a source as it was at a build, checked by its exact commit ([#57](https://github.com/git-rhizoid/rhizoid/pull/57)) ([61bc26e])


### Miscellaneous
- Release v0.1.0 ([#9](https://github.com/git-rhizoid/rhizoid/pull/9)) ([928f8e1])
- Release v0.1.1 ([#10](https://github.com/git-rhizoid/rhizoid/pull/10)) ([dbe7a85])
- Release v0.2.0 ([#14](https://github.com/git-rhizoid/rhizoid/pull/14)) ([eb0d679])
- Release v0.2.1 ([#16](https://github.com/git-rhizoid/rhizoid/pull/16)) ([3898cbe])
- Release v0.2.2 ([#18](https://github.com/git-rhizoid/rhizoid/pull/18)) ([a577486])
- Release v0.2.3 ([#21](https://github.com/git-rhizoid/rhizoid/pull/21)) ([bb2322b])
- Release v0.2.4 ([#24](https://github.com/git-rhizoid/rhizoid/pull/24)) ([514d7e7])
- Release v0.2.5 ([#26](https://github.com/git-rhizoid/rhizoid/pull/26)) ([606c795])
- Release v0.2.6 ([#28](https://github.com/git-rhizoid/rhizoid/pull/28)) ([9295128])
- Release v0.3.0 ([#30](https://github.com/git-rhizoid/rhizoid/pull/30)) ([d99ddaa])
- Release v0.3.1 ([#32](https://github.com/git-rhizoid/rhizoid/pull/32)) ([65721b8])
- Release v0.3.2 ([#34](https://github.com/git-rhizoid/rhizoid/pull/34)) ([49e671c])
- Release v0.3.3 ([#37](https://github.com/git-rhizoid/rhizoid/pull/37)) ([5420860])
- Release v0.3.4 ([#40](https://github.com/git-rhizoid/rhizoid/pull/40)) ([304411e])
- Release v0.3.5 ([#42](https://github.com/git-rhizoid/rhizoid/pull/42)) ([1bf27f2])
- Release v0.3.6 ([#44](https://github.com/git-rhizoid/rhizoid/pull/44)) ([c8ef70f])
- Release v0.3.7 ([#46](https://github.com/git-rhizoid/rhizoid/pull/46)) ([87dcca7])
- Release v0.3.8 ([#48](https://github.com/git-rhizoid/rhizoid/pull/48)) ([d54d49e])
- Release v0.3.9 ([#50](https://github.com/git-rhizoid/rhizoid/pull/50)) ([e6fef90])
- Release v0.3.10 ([#52](https://github.com/git-rhizoid/rhizoid/pull/52)) ([7ab5a60])
- Release v0.3.11 ([#54](https://github.com/git-rhizoid/rhizoid/pull/54)) ([3bcbb18])
- Release v0.3.12 ([#56](https://github.com/git-rhizoid/rhizoid/pull/56)) ([0984df4])
- Release v0.3.13 ([#58](https://github.com/git-rhizoid/rhizoid/pull/58)) ([12fac4b])
- Release v0.3.14 ([#63](https://github.com/git-rhizoid/rhizoid/pull/63)) ([2238add])



## [0.3.14]


### Bug Fixes
- Status asks origin and the named releases source, not only the clone's own refs ([#17](https://github.com/git-rhizoid/rhizoid/pull/17)) ([5384f37])
- Send-back drafts: numbered past versions sent, replaced safely on a re-run ([#19](https://github.com/git-rhizoid/rhizoid/pull/19)) ([d485f9b])
- A tool names what its gate may change, committed with the pin ([#23](https://github.com/git-rhizoid/rhizoid/pull/23)) ([f99d220])
- An integration cutting tracks its releases source, and update pushes nothing for it ([#31](https://github.com/git-rhizoid/rhizoid/pull/31)) ([3a7ad52])
- A tool pin's key may have quoted parts, as a Cargo [patch."URL"] entry does ([#33](https://github.com/git-rhizoid/rhizoid/pull/33)) ([bd9e9ff])
- A tag origin moved is a tag-origin finding; a failed git call always says why ([#36](https://github.com/git-rhizoid/rhizoid/pull/36)) ([8963ccc])
- Follow lays a base in the folder its root tad.toml names, its pin at the root ([#61](https://github.com/git-rhizoid/rhizoid/pull/61)) ([f2394fa])


### CI/CD
- Release as git tags and GitHub releases, not through crates.io ([#8](https://github.com/git-rhizoid/rhizoid/pull/8)) ([f00a451])


### Features
- Implement the boundary layer (manifest, CLI, ports) as a two-crate workspace ([#1](https://github.com/git-rhizoid/rhizoid/pull/1)) ([5f39def])
- Rhizoid status reads every edge of a repository graph, and agrees with graph-drift.sh ([#7](https://github.com/git-rhizoid/rhizoid/pull/7)) ([39845af])
- Rhizoid assemble merges a named list of branches onto its base and tags it ([#12](https://github.com/git-rhizoid/rhizoid/pull/12)) ([3e9efcb])
- Rhizoid status reads integration edges; assemble ends worktrees, reuses unchanged tags, stays general ([#13](https://github.com/git-rhizoid/rhizoid/pull/13)) **[BREAKING]** ([bc3928d])
- Rhizoid send-back makes a branch a series version for its upstream ([#15](https://github.com/git-rhizoid/rhizoid/pull/15)) ([d7158a9])
- Rhizoid bump keeps every pin in one place and bumps tool pins on branches ([#22](https://github.com/git-rhizoid/rhizoid/pull/22)) ([de65654])
- Rhizoid follow lays a slice exactly as idealkb's follow.sh does ([#25](https://github.com/git-rhizoid/rhizoid/pull/25)) ([2daaf9a])
- Bump now moves slice pins through follow, on a branch, gated ([#27](https://github.com/git-rhizoid/rhizoid/pull/27)) ([7356a99])
- Rhizcut takes and keeps cuttings, recorded in the graph ([#29](https://github.com/git-rhizoid/rhizoid/pull/29)) **[BREAKING]** ([788dbd4])
- Cuttings release RELEASE-cut.N tags that bump pins, ordered by release then N ([#35](https://github.com/git-rhizoid/rhizoid/pull/35)) ([7358c36])
- Status reads a slice follower's own files as declared: a reason in [why] is current ([#38](https://github.com/git-rhizoid/rhizoid/pull/38)) ([5e0c0ae])
- Each pin's one mover is named on its edge (moved_by); bump now moves only its own ([#39](https://github.com/git-rhizoid/rhizoid/pull/39)) ([c29438b])
- One pin, one place: status names a second copy of a pin's tag name; bump refuses it ([#41](https://github.com/git-rhizoid/rhizoid/pull/41)) ([efc5331])
- Bump now --land lands each bump through the follower's checks; an hourly user timer runs it ([#43](https://github.com/git-rhizoid/rhizoid/pull/43)) ([8cbafb6])
- Pin-copies skips the files a follower marks rhizoid-records in its .gitattributes ([#45](https://github.com/git-rhizoid/rhizoid/pull/45)) ([51b7750])
- The graph covers a pin table whole; bump now ends 0 past a standing refusal ([#47](https://github.com/git-rhizoid/rhizoid/pull/47)) ([b0c2eea])
- A bump whose gate failed is a draft pull request; a newer release's replaces it ([#51](https://github.com/git-rhizoid/rhizoid/pull/51)) ([38dc88b])
- Bump keeps a failed gate's whole output: all in the report, head and tail in the draft ([#53](https://github.com/git-rhizoid/rhizoid/pull/53)) ([b2496f8])
- A [[reference]] edge keeps a source as it was at a build, checked by its exact commit ([#57](https://github.com/git-rhizoid/rhizoid/pull/57)) ([61bc26e])


### Miscellaneous
- Release v0.1.0 ([#9](https://github.com/git-rhizoid/rhizoid/pull/9)) ([928f8e1])
- Release v0.1.1 ([#10](https://github.com/git-rhizoid/rhizoid/pull/10)) ([dbe7a85])
- Release v0.2.0 ([#14](https://github.com/git-rhizoid/rhizoid/pull/14)) ([eb0d679])
- Release v0.2.1 ([#16](https://github.com/git-rhizoid/rhizoid/pull/16)) ([3898cbe])
- Release v0.2.2 ([#18](https://github.com/git-rhizoid/rhizoid/pull/18)) ([a577486])
- Release v0.2.3 ([#21](https://github.com/git-rhizoid/rhizoid/pull/21)) ([bb2322b])
- Release v0.2.4 ([#24](https://github.com/git-rhizoid/rhizoid/pull/24)) ([514d7e7])
- Release v0.2.5 ([#26](https://github.com/git-rhizoid/rhizoid/pull/26)) ([606c795])
- Release v0.2.6 ([#28](https://github.com/git-rhizoid/rhizoid/pull/28)) ([9295128])
- Release v0.3.0 ([#30](https://github.com/git-rhizoid/rhizoid/pull/30)) ([d99ddaa])
- Release v0.3.1 ([#32](https://github.com/git-rhizoid/rhizoid/pull/32)) ([65721b8])
- Release v0.3.2 ([#34](https://github.com/git-rhizoid/rhizoid/pull/34)) ([49e671c])
- Release v0.3.3 ([#37](https://github.com/git-rhizoid/rhizoid/pull/37)) ([5420860])
- Release v0.3.4 ([#40](https://github.com/git-rhizoid/rhizoid/pull/40)) ([304411e])
- Release v0.3.5 ([#42](https://github.com/git-rhizoid/rhizoid/pull/42)) ([1bf27f2])
- Release v0.3.6 ([#44](https://github.com/git-rhizoid/rhizoid/pull/44)) ([c8ef70f])
- Release v0.3.7 ([#46](https://github.com/git-rhizoid/rhizoid/pull/46)) ([87dcca7])
- Release v0.3.8 ([#48](https://github.com/git-rhizoid/rhizoid/pull/48)) ([d54d49e])
- Release v0.3.9 ([#50](https://github.com/git-rhizoid/rhizoid/pull/50)) ([e6fef90])
- Release v0.3.10 ([#52](https://github.com/git-rhizoid/rhizoid/pull/52)) ([7ab5a60])
- Release v0.3.11 ([#54](https://github.com/git-rhizoid/rhizoid/pull/54)) ([3bcbb18])
- Release v0.3.12 ([#56](https://github.com/git-rhizoid/rhizoid/pull/56)) ([0984df4])
- Release v0.3.13 ([#58](https://github.com/git-rhizoid/rhizoid/pull/58)) ([12fac4b])



## [0.3.13]


### Bug Fixes
- Status asks origin and the named releases source, not only the clone's own refs ([#17](https://github.com/git-rhizoid/rhizoid/pull/17)) ([5384f37])
- Send-back drafts: numbered past versions sent, replaced safely on a re-run ([#19](https://github.com/git-rhizoid/rhizoid/pull/19)) ([d485f9b])
- A tool names what its gate may change, committed with the pin ([#23](https://github.com/git-rhizoid/rhizoid/pull/23)) ([f99d220])
- An integration cutting tracks its releases source, and update pushes nothing for it ([#31](https://github.com/git-rhizoid/rhizoid/pull/31)) ([3a7ad52])
- A tool pin's key may have quoted parts, as a Cargo [patch."URL"] entry does ([#33](https://github.com/git-rhizoid/rhizoid/pull/33)) ([bd9e9ff])
- A tag origin moved is a tag-origin finding; a failed git call always says why ([#36](https://github.com/git-rhizoid/rhizoid/pull/36)) ([8963ccc])


### CI/CD
- Release as git tags and GitHub releases, not through crates.io ([#8](https://github.com/git-rhizoid/rhizoid/pull/8)) ([f00a451])


### Features
- Implement the boundary layer (manifest, CLI, ports) as a two-crate workspace ([#1](https://github.com/git-rhizoid/rhizoid/pull/1)) ([5f39def])
- Rhizoid status reads every edge of a repository graph, and agrees with graph-drift.sh ([#7](https://github.com/git-rhizoid/rhizoid/pull/7)) ([39845af])
- Rhizoid assemble merges a named list of branches onto its base and tags it ([#12](https://github.com/git-rhizoid/rhizoid/pull/12)) ([3e9efcb])
- Rhizoid status reads integration edges; assemble ends worktrees, reuses unchanged tags, stays general ([#13](https://github.com/git-rhizoid/rhizoid/pull/13)) **[BREAKING]** ([bc3928d])
- Rhizoid send-back makes a branch a series version for its upstream ([#15](https://github.com/git-rhizoid/rhizoid/pull/15)) ([d7158a9])
- Rhizoid bump keeps every pin in one place and bumps tool pins on branches ([#22](https://github.com/git-rhizoid/rhizoid/pull/22)) ([de65654])
- Rhizoid follow lays a slice exactly as idealkb's follow.sh does ([#25](https://github.com/git-rhizoid/rhizoid/pull/25)) ([2daaf9a])
- Bump now moves slice pins through follow, on a branch, gated ([#27](https://github.com/git-rhizoid/rhizoid/pull/27)) ([7356a99])
- Rhizcut takes and keeps cuttings, recorded in the graph ([#29](https://github.com/git-rhizoid/rhizoid/pull/29)) **[BREAKING]** ([788dbd4])
- Cuttings release RELEASE-cut.N tags that bump pins, ordered by release then N ([#35](https://github.com/git-rhizoid/rhizoid/pull/35)) ([7358c36])
- Status reads a slice follower's own files as declared: a reason in [why] is current ([#38](https://github.com/git-rhizoid/rhizoid/pull/38)) ([5e0c0ae])
- Each pin's one mover is named on its edge (moved_by); bump now moves only its own ([#39](https://github.com/git-rhizoid/rhizoid/pull/39)) ([c29438b])
- One pin, one place: status names a second copy of a pin's tag name; bump refuses it ([#41](https://github.com/git-rhizoid/rhizoid/pull/41)) ([efc5331])
- Bump now --land lands each bump through the follower's checks; an hourly user timer runs it ([#43](https://github.com/git-rhizoid/rhizoid/pull/43)) ([8cbafb6])
- Pin-copies skips the files a follower marks rhizoid-records in its .gitattributes ([#45](https://github.com/git-rhizoid/rhizoid/pull/45)) ([51b7750])
- The graph covers a pin table whole; bump now ends 0 past a standing refusal ([#47](https://github.com/git-rhizoid/rhizoid/pull/47)) ([b0c2eea])
- A bump whose gate failed is a draft pull request; a newer release's replaces it ([#51](https://github.com/git-rhizoid/rhizoid/pull/51)) ([38dc88b])
- Bump keeps a failed gate's whole output: all in the report, head and tail in the draft ([#53](https://github.com/git-rhizoid/rhizoid/pull/53)) ([b2496f8])
- A [[reference]] edge keeps a source as it was at a build, checked by its exact commit ([#57](https://github.com/git-rhizoid/rhizoid/pull/57)) ([61bc26e])


### Miscellaneous
- Release v0.1.0 ([#9](https://github.com/git-rhizoid/rhizoid/pull/9)) ([928f8e1])
- Release v0.1.1 ([#10](https://github.com/git-rhizoid/rhizoid/pull/10)) ([dbe7a85])
- Release v0.2.0 ([#14](https://github.com/git-rhizoid/rhizoid/pull/14)) ([eb0d679])
- Release v0.2.1 ([#16](https://github.com/git-rhizoid/rhizoid/pull/16)) ([3898cbe])
- Release v0.2.2 ([#18](https://github.com/git-rhizoid/rhizoid/pull/18)) ([a577486])
- Release v0.2.3 ([#21](https://github.com/git-rhizoid/rhizoid/pull/21)) ([bb2322b])
- Release v0.2.4 ([#24](https://github.com/git-rhizoid/rhizoid/pull/24)) ([514d7e7])
- Release v0.2.5 ([#26](https://github.com/git-rhizoid/rhizoid/pull/26)) ([606c795])
- Release v0.2.6 ([#28](https://github.com/git-rhizoid/rhizoid/pull/28)) ([9295128])
- Release v0.3.0 ([#30](https://github.com/git-rhizoid/rhizoid/pull/30)) ([d99ddaa])
- Release v0.3.1 ([#32](https://github.com/git-rhizoid/rhizoid/pull/32)) ([65721b8])
- Release v0.3.2 ([#34](https://github.com/git-rhizoid/rhizoid/pull/34)) ([49e671c])
- Release v0.3.3 ([#37](https://github.com/git-rhizoid/rhizoid/pull/37)) ([5420860])
- Release v0.3.4 ([#40](https://github.com/git-rhizoid/rhizoid/pull/40)) ([304411e])
- Release v0.3.5 ([#42](https://github.com/git-rhizoid/rhizoid/pull/42)) ([1bf27f2])
- Release v0.3.6 ([#44](https://github.com/git-rhizoid/rhizoid/pull/44)) ([c8ef70f])
- Release v0.3.7 ([#46](https://github.com/git-rhizoid/rhizoid/pull/46)) ([87dcca7])
- Release v0.3.8 ([#48](https://github.com/git-rhizoid/rhizoid/pull/48)) ([d54d49e])
- Release v0.3.9 ([#50](https://github.com/git-rhizoid/rhizoid/pull/50)) ([e6fef90])
- Release v0.3.10 ([#52](https://github.com/git-rhizoid/rhizoid/pull/52)) ([7ab5a60])
- Release v0.3.11 ([#54](https://github.com/git-rhizoid/rhizoid/pull/54)) ([3bcbb18])
- Release v0.3.12 ([#56](https://github.com/git-rhizoid/rhizoid/pull/56)) ([0984df4])



## [0.3.12]


### Bug Fixes
- Status asks origin and the named releases source, not only the clone's own refs ([#17](https://github.com/git-rhizoid/rhizoid/pull/17)) ([5384f37])
- Send-back drafts: numbered past versions sent, replaced safely on a re-run ([#19](https://github.com/git-rhizoid/rhizoid/pull/19)) ([d485f9b])
- A tool names what its gate may change, committed with the pin ([#23](https://github.com/git-rhizoid/rhizoid/pull/23)) ([f99d220])
- An integration cutting tracks its releases source, and update pushes nothing for it ([#31](https://github.com/git-rhizoid/rhizoid/pull/31)) ([3a7ad52])
- A tool pin's key may have quoted parts, as a Cargo [patch."URL"] entry does ([#33](https://github.com/git-rhizoid/rhizoid/pull/33)) ([bd9e9ff])
- A tag origin moved is a tag-origin finding; a failed git call always says why ([#36](https://github.com/git-rhizoid/rhizoid/pull/36)) ([8963ccc])


### CI/CD
- Release as git tags and GitHub releases, not through crates.io ([#8](https://github.com/git-rhizoid/rhizoid/pull/8)) ([f00a451])


### Features
- Implement the boundary layer (manifest, CLI, ports) as a two-crate workspace ([#1](https://github.com/git-rhizoid/rhizoid/pull/1)) ([5f39def])
- Rhizoid status reads every edge of a repository graph, and agrees with graph-drift.sh ([#7](https://github.com/git-rhizoid/rhizoid/pull/7)) ([39845af])
- Rhizoid assemble merges a named list of branches onto its base and tags it ([#12](https://github.com/git-rhizoid/rhizoid/pull/12)) ([3e9efcb])
- Rhizoid status reads integration edges; assemble ends worktrees, reuses unchanged tags, stays general ([#13](https://github.com/git-rhizoid/rhizoid/pull/13)) **[BREAKING]** ([bc3928d])
- Rhizoid send-back makes a branch a series version for its upstream ([#15](https://github.com/git-rhizoid/rhizoid/pull/15)) ([d7158a9])
- Rhizoid bump keeps every pin in one place and bumps tool pins on branches ([#22](https://github.com/git-rhizoid/rhizoid/pull/22)) ([de65654])
- Rhizoid follow lays a slice exactly as idealkb's follow.sh does ([#25](https://github.com/git-rhizoid/rhizoid/pull/25)) ([2daaf9a])
- Bump now moves slice pins through follow, on a branch, gated ([#27](https://github.com/git-rhizoid/rhizoid/pull/27)) ([7356a99])
- Rhizcut takes and keeps cuttings, recorded in the graph ([#29](https://github.com/git-rhizoid/rhizoid/pull/29)) **[BREAKING]** ([788dbd4])
- Cuttings release RELEASE-cut.N tags that bump pins, ordered by release then N ([#35](https://github.com/git-rhizoid/rhizoid/pull/35)) ([7358c36])
- Status reads a slice follower's own files as declared: a reason in [why] is current ([#38](https://github.com/git-rhizoid/rhizoid/pull/38)) ([5e0c0ae])
- Each pin's one mover is named on its edge (moved_by); bump now moves only its own ([#39](https://github.com/git-rhizoid/rhizoid/pull/39)) ([c29438b])
- One pin, one place: status names a second copy of a pin's tag name; bump refuses it ([#41](https://github.com/git-rhizoid/rhizoid/pull/41)) ([efc5331])
- Bump now --land lands each bump through the follower's checks; an hourly user timer runs it ([#43](https://github.com/git-rhizoid/rhizoid/pull/43)) ([8cbafb6])
- Pin-copies skips the files a follower marks rhizoid-records in its .gitattributes ([#45](https://github.com/git-rhizoid/rhizoid/pull/45)) ([51b7750])
- The graph covers a pin table whole; bump now ends 0 past a standing refusal ([#47](https://github.com/git-rhizoid/rhizoid/pull/47)) ([b0c2eea])
- A bump whose gate failed is a draft pull request; a newer release's replaces it ([#51](https://github.com/git-rhizoid/rhizoid/pull/51)) ([38dc88b])
- Bump keeps a failed gate's whole output: all in the report, head and tail in the draft ([#53](https://github.com/git-rhizoid/rhizoid/pull/53)) ([b2496f8])


### Miscellaneous
- Release v0.1.0 ([#9](https://github.com/git-rhizoid/rhizoid/pull/9)) ([928f8e1])
- Release v0.1.1 ([#10](https://github.com/git-rhizoid/rhizoid/pull/10)) ([dbe7a85])
- Release v0.2.0 ([#14](https://github.com/git-rhizoid/rhizoid/pull/14)) ([eb0d679])
- Release v0.2.1 ([#16](https://github.com/git-rhizoid/rhizoid/pull/16)) ([3898cbe])
- Release v0.2.2 ([#18](https://github.com/git-rhizoid/rhizoid/pull/18)) ([a577486])
- Release v0.2.3 ([#21](https://github.com/git-rhizoid/rhizoid/pull/21)) ([bb2322b])
- Release v0.2.4 ([#24](https://github.com/git-rhizoid/rhizoid/pull/24)) ([514d7e7])
- Release v0.2.5 ([#26](https://github.com/git-rhizoid/rhizoid/pull/26)) ([606c795])
- Release v0.2.6 ([#28](https://github.com/git-rhizoid/rhizoid/pull/28)) ([9295128])
- Release v0.3.0 ([#30](https://github.com/git-rhizoid/rhizoid/pull/30)) ([d99ddaa])
- Release v0.3.1 ([#32](https://github.com/git-rhizoid/rhizoid/pull/32)) ([65721b8])
- Release v0.3.2 ([#34](https://github.com/git-rhizoid/rhizoid/pull/34)) ([49e671c])
- Release v0.3.3 ([#37](https://github.com/git-rhizoid/rhizoid/pull/37)) ([5420860])
- Release v0.3.4 ([#40](https://github.com/git-rhizoid/rhizoid/pull/40)) ([304411e])
- Release v0.3.5 ([#42](https://github.com/git-rhizoid/rhizoid/pull/42)) ([1bf27f2])
- Release v0.3.6 ([#44](https://github.com/git-rhizoid/rhizoid/pull/44)) ([c8ef70f])
- Release v0.3.7 ([#46](https://github.com/git-rhizoid/rhizoid/pull/46)) ([87dcca7])
- Release v0.3.8 ([#48](https://github.com/git-rhizoid/rhizoid/pull/48)) ([d54d49e])
- Release v0.3.9 ([#50](https://github.com/git-rhizoid/rhizoid/pull/50)) ([e6fef90])
- Release v0.3.10 ([#52](https://github.com/git-rhizoid/rhizoid/pull/52)) ([7ab5a60])
- Release v0.3.11 ([#54](https://github.com/git-rhizoid/rhizoid/pull/54)) ([3bcbb18])



## [0.3.11]


### Bug Fixes
- Status asks origin and the named releases source, not only the clone's own refs ([#17](https://github.com/git-rhizoid/rhizoid/pull/17)) ([5384f37])
- Send-back drafts: numbered past versions sent, replaced safely on a re-run ([#19](https://github.com/git-rhizoid/rhizoid/pull/19)) ([d485f9b])
- A tool names what its gate may change, committed with the pin ([#23](https://github.com/git-rhizoid/rhizoid/pull/23)) ([f99d220])
- An integration cutting tracks its releases source, and update pushes nothing for it ([#31](https://github.com/git-rhizoid/rhizoid/pull/31)) ([3a7ad52])
- A tool pin's key may have quoted parts, as a Cargo [patch."URL"] entry does ([#33](https://github.com/git-rhizoid/rhizoid/pull/33)) ([bd9e9ff])
- A tag origin moved is a tag-origin finding; a failed git call always says why ([#36](https://github.com/git-rhizoid/rhizoid/pull/36)) ([8963ccc])


### CI/CD
- Release as git tags and GitHub releases, not through crates.io ([#8](https://github.com/git-rhizoid/rhizoid/pull/8)) ([f00a451])


### Features
- Implement the boundary layer (manifest, CLI, ports) as a two-crate workspace ([#1](https://github.com/git-rhizoid/rhizoid/pull/1)) ([5f39def])
- Rhizoid status reads every edge of a repository graph, and agrees with graph-drift.sh ([#7](https://github.com/git-rhizoid/rhizoid/pull/7)) ([39845af])
- Rhizoid assemble merges a named list of branches onto its base and tags it ([#12](https://github.com/git-rhizoid/rhizoid/pull/12)) ([3e9efcb])
- Rhizoid status reads integration edges; assemble ends worktrees, reuses unchanged tags, stays general ([#13](https://github.com/git-rhizoid/rhizoid/pull/13)) **[BREAKING]** ([bc3928d])
- Rhizoid send-back makes a branch a series version for its upstream ([#15](https://github.com/git-rhizoid/rhizoid/pull/15)) ([d7158a9])
- Rhizoid bump keeps every pin in one place and bumps tool pins on branches ([#22](https://github.com/git-rhizoid/rhizoid/pull/22)) ([de65654])
- Rhizoid follow lays a slice exactly as idealkb's follow.sh does ([#25](https://github.com/git-rhizoid/rhizoid/pull/25)) ([2daaf9a])
- Bump now moves slice pins through follow, on a branch, gated ([#27](https://github.com/git-rhizoid/rhizoid/pull/27)) ([7356a99])
- Rhizcut takes and keeps cuttings, recorded in the graph ([#29](https://github.com/git-rhizoid/rhizoid/pull/29)) **[BREAKING]** ([788dbd4])
- Cuttings release RELEASE-cut.N tags that bump pins, ordered by release then N ([#35](https://github.com/git-rhizoid/rhizoid/pull/35)) ([7358c36])
- Status reads a slice follower's own files as declared: a reason in [why] is current ([#38](https://github.com/git-rhizoid/rhizoid/pull/38)) ([5e0c0ae])
- Each pin's one mover is named on its edge (moved_by); bump now moves only its own ([#39](https://github.com/git-rhizoid/rhizoid/pull/39)) ([c29438b])
- One pin, one place: status names a second copy of a pin's tag name; bump refuses it ([#41](https://github.com/git-rhizoid/rhizoid/pull/41)) ([efc5331])
- Bump now --land lands each bump through the follower's checks; an hourly user timer runs it ([#43](https://github.com/git-rhizoid/rhizoid/pull/43)) ([8cbafb6])
- Pin-copies skips the files a follower marks rhizoid-records in its .gitattributes ([#45](https://github.com/git-rhizoid/rhizoid/pull/45)) ([51b7750])
- The graph covers a pin table whole; bump now ends 0 past a standing refusal ([#47](https://github.com/git-rhizoid/rhizoid/pull/47)) ([b0c2eea])
- A bump whose gate failed is a draft pull request; a newer release's replaces it ([#51](https://github.com/git-rhizoid/rhizoid/pull/51)) ([38dc88b])
- Bump keeps a failed gate's whole output: all in the report, head and tail in the draft ([#53](https://github.com/git-rhizoid/rhizoid/pull/53)) ([b2496f8])


### Miscellaneous
- Release v0.1.0 ([#9](https://github.com/git-rhizoid/rhizoid/pull/9)) ([928f8e1])
- Release v0.1.1 ([#10](https://github.com/git-rhizoid/rhizoid/pull/10)) ([dbe7a85])
- Release v0.2.0 ([#14](https://github.com/git-rhizoid/rhizoid/pull/14)) ([eb0d679])
- Release v0.2.1 ([#16](https://github.com/git-rhizoid/rhizoid/pull/16)) ([3898cbe])
- Release v0.2.2 ([#18](https://github.com/git-rhizoid/rhizoid/pull/18)) ([a577486])
- Release v0.2.3 ([#21](https://github.com/git-rhizoid/rhizoid/pull/21)) ([bb2322b])
- Release v0.2.4 ([#24](https://github.com/git-rhizoid/rhizoid/pull/24)) ([514d7e7])
- Release v0.2.5 ([#26](https://github.com/git-rhizoid/rhizoid/pull/26)) ([606c795])
- Release v0.2.6 ([#28](https://github.com/git-rhizoid/rhizoid/pull/28)) ([9295128])
- Release v0.3.0 ([#30](https://github.com/git-rhizoid/rhizoid/pull/30)) ([d99ddaa])
- Release v0.3.1 ([#32](https://github.com/git-rhizoid/rhizoid/pull/32)) ([65721b8])
- Release v0.3.2 ([#34](https://github.com/git-rhizoid/rhizoid/pull/34)) ([49e671c])
- Release v0.3.3 ([#37](https://github.com/git-rhizoid/rhizoid/pull/37)) ([5420860])
- Release v0.3.4 ([#40](https://github.com/git-rhizoid/rhizoid/pull/40)) ([304411e])
- Release v0.3.5 ([#42](https://github.com/git-rhizoid/rhizoid/pull/42)) ([1bf27f2])
- Release v0.3.6 ([#44](https://github.com/git-rhizoid/rhizoid/pull/44)) ([c8ef70f])
- Release v0.3.7 ([#46](https://github.com/git-rhizoid/rhizoid/pull/46)) ([87dcca7])
- Release v0.3.8 ([#48](https://github.com/git-rhizoid/rhizoid/pull/48)) ([d54d49e])
- Release v0.3.9 ([#50](https://github.com/git-rhizoid/rhizoid/pull/50)) ([e6fef90])
- Release v0.3.10 ([#52](https://github.com/git-rhizoid/rhizoid/pull/52)) ([7ab5a60])



## [0.3.10]


### Bug Fixes
- Status asks origin and the named releases source, not only the clone's own refs ([#17](https://github.com/git-rhizoid/rhizoid/pull/17)) ([5384f37])
- Send-back drafts: numbered past versions sent, replaced safely on a re-run ([#19](https://github.com/git-rhizoid/rhizoid/pull/19)) ([d485f9b])
- A tool names what its gate may change, committed with the pin ([#23](https://github.com/git-rhizoid/rhizoid/pull/23)) ([f99d220])
- An integration cutting tracks its releases source, and update pushes nothing for it ([#31](https://github.com/git-rhizoid/rhizoid/pull/31)) ([3a7ad52])
- A tool pin's key may have quoted parts, as a Cargo [patch."URL"] entry does ([#33](https://github.com/git-rhizoid/rhizoid/pull/33)) ([bd9e9ff])
- A tag origin moved is a tag-origin finding; a failed git call always says why ([#36](https://github.com/git-rhizoid/rhizoid/pull/36)) ([8963ccc])


### CI/CD
- Release as git tags and GitHub releases, not through crates.io ([#8](https://github.com/git-rhizoid/rhizoid/pull/8)) ([f00a451])


### Features
- Implement the boundary layer (manifest, CLI, ports) as a two-crate workspace ([#1](https://github.com/git-rhizoid/rhizoid/pull/1)) ([5f39def])
- Rhizoid status reads every edge of a repository graph, and agrees with graph-drift.sh ([#7](https://github.com/git-rhizoid/rhizoid/pull/7)) ([39845af])
- Rhizoid assemble merges a named list of branches onto its base and tags it ([#12](https://github.com/git-rhizoid/rhizoid/pull/12)) ([3e9efcb])
- Rhizoid status reads integration edges; assemble ends worktrees, reuses unchanged tags, stays general ([#13](https://github.com/git-rhizoid/rhizoid/pull/13)) **[BREAKING]** ([bc3928d])
- Rhizoid send-back makes a branch a series version for its upstream ([#15](https://github.com/git-rhizoid/rhizoid/pull/15)) ([d7158a9])
- Rhizoid bump keeps every pin in one place and bumps tool pins on branches ([#22](https://github.com/git-rhizoid/rhizoid/pull/22)) ([de65654])
- Rhizoid follow lays a slice exactly as idealkb's follow.sh does ([#25](https://github.com/git-rhizoid/rhizoid/pull/25)) ([2daaf9a])
- Bump now moves slice pins through follow, on a branch, gated ([#27](https://github.com/git-rhizoid/rhizoid/pull/27)) ([7356a99])
- Rhizcut takes and keeps cuttings, recorded in the graph ([#29](https://github.com/git-rhizoid/rhizoid/pull/29)) **[BREAKING]** ([788dbd4])
- Cuttings release RELEASE-cut.N tags that bump pins, ordered by release then N ([#35](https://github.com/git-rhizoid/rhizoid/pull/35)) ([7358c36])
- Status reads a slice follower's own files as declared: a reason in [why] is current ([#38](https://github.com/git-rhizoid/rhizoid/pull/38)) ([5e0c0ae])
- Each pin's one mover is named on its edge (moved_by); bump now moves only its own ([#39](https://github.com/git-rhizoid/rhizoid/pull/39)) ([c29438b])
- One pin, one place: status names a second copy of a pin's tag name; bump refuses it ([#41](https://github.com/git-rhizoid/rhizoid/pull/41)) ([efc5331])
- Bump now --land lands each bump through the follower's checks; an hourly user timer runs it ([#43](https://github.com/git-rhizoid/rhizoid/pull/43)) ([8cbafb6])
- Pin-copies skips the files a follower marks rhizoid-records in its .gitattributes ([#45](https://github.com/git-rhizoid/rhizoid/pull/45)) ([51b7750])
- The graph covers a pin table whole; bump now ends 0 past a standing refusal ([#47](https://github.com/git-rhizoid/rhizoid/pull/47)) ([b0c2eea])
- A bump whose gate failed is a draft pull request; a newer release's replaces it ([#51](https://github.com/git-rhizoid/rhizoid/pull/51)) ([38dc88b])


### Miscellaneous
- Release v0.1.0 ([#9](https://github.com/git-rhizoid/rhizoid/pull/9)) ([928f8e1])
- Release v0.1.1 ([#10](https://github.com/git-rhizoid/rhizoid/pull/10)) ([dbe7a85])
- Release v0.2.0 ([#14](https://github.com/git-rhizoid/rhizoid/pull/14)) ([eb0d679])
- Release v0.2.1 ([#16](https://github.com/git-rhizoid/rhizoid/pull/16)) ([3898cbe])
- Release v0.2.2 ([#18](https://github.com/git-rhizoid/rhizoid/pull/18)) ([a577486])
- Release v0.2.3 ([#21](https://github.com/git-rhizoid/rhizoid/pull/21)) ([bb2322b])
- Release v0.2.4 ([#24](https://github.com/git-rhizoid/rhizoid/pull/24)) ([514d7e7])
- Release v0.2.5 ([#26](https://github.com/git-rhizoid/rhizoid/pull/26)) ([606c795])
- Release v0.2.6 ([#28](https://github.com/git-rhizoid/rhizoid/pull/28)) ([9295128])
- Release v0.3.0 ([#30](https://github.com/git-rhizoid/rhizoid/pull/30)) ([d99ddaa])
- Release v0.3.1 ([#32](https://github.com/git-rhizoid/rhizoid/pull/32)) ([65721b8])
- Release v0.3.2 ([#34](https://github.com/git-rhizoid/rhizoid/pull/34)) ([49e671c])
- Release v0.3.3 ([#37](https://github.com/git-rhizoid/rhizoid/pull/37)) ([5420860])
- Release v0.3.4 ([#40](https://github.com/git-rhizoid/rhizoid/pull/40)) ([304411e])
- Release v0.3.5 ([#42](https://github.com/git-rhizoid/rhizoid/pull/42)) ([1bf27f2])
- Release v0.3.6 ([#44](https://github.com/git-rhizoid/rhizoid/pull/44)) ([c8ef70f])
- Release v0.3.7 ([#46](https://github.com/git-rhizoid/rhizoid/pull/46)) ([87dcca7])
- Release v0.3.8 ([#48](https://github.com/git-rhizoid/rhizoid/pull/48)) ([d54d49e])
- Release v0.3.9 ([#50](https://github.com/git-rhizoid/rhizoid/pull/50)) ([e6fef90])



## [0.3.9]


### Bug Fixes
- Status asks origin and the named releases source, not only the clone's own refs ([#17](https://github.com/git-rhizoid/rhizoid/pull/17)) ([5384f37])
- Send-back drafts: numbered past versions sent, replaced safely on a re-run ([#19](https://github.com/git-rhizoid/rhizoid/pull/19)) ([d485f9b])
- A tool names what its gate may change, committed with the pin ([#23](https://github.com/git-rhizoid/rhizoid/pull/23)) ([f99d220])
- An integration cutting tracks its releases source, and update pushes nothing for it ([#31](https://github.com/git-rhizoid/rhizoid/pull/31)) ([3a7ad52])
- A tool pin's key may have quoted parts, as a Cargo [patch."URL"] entry does ([#33](https://github.com/git-rhizoid/rhizoid/pull/33)) ([bd9e9ff])
- A tag origin moved is a tag-origin finding; a failed git call always says why ([#36](https://github.com/git-rhizoid/rhizoid/pull/36)) ([8963ccc])


### CI/CD
- Release as git tags and GitHub releases, not through crates.io ([#8](https://github.com/git-rhizoid/rhizoid/pull/8)) ([f00a451])


### Features
- Implement the boundary layer (manifest, CLI, ports) as a two-crate workspace ([#1](https://github.com/git-rhizoid/rhizoid/pull/1)) ([5f39def])
- Rhizoid status reads every edge of a repository graph, and agrees with graph-drift.sh ([#7](https://github.com/git-rhizoid/rhizoid/pull/7)) ([39845af])
- Rhizoid assemble merges a named list of branches onto its base and tags it ([#12](https://github.com/git-rhizoid/rhizoid/pull/12)) ([3e9efcb])
- Rhizoid status reads integration edges; assemble ends worktrees, reuses unchanged tags, stays general ([#13](https://github.com/git-rhizoid/rhizoid/pull/13)) **[BREAKING]** ([bc3928d])
- Rhizoid send-back makes a branch a series version for its upstream ([#15](https://github.com/git-rhizoid/rhizoid/pull/15)) ([d7158a9])
- Rhizoid bump keeps every pin in one place and bumps tool pins on branches ([#22](https://github.com/git-rhizoid/rhizoid/pull/22)) ([de65654])
- Rhizoid follow lays a slice exactly as idealkb's follow.sh does ([#25](https://github.com/git-rhizoid/rhizoid/pull/25)) ([2daaf9a])
- Bump now moves slice pins through follow, on a branch, gated ([#27](https://github.com/git-rhizoid/rhizoid/pull/27)) ([7356a99])
- Rhizcut takes and keeps cuttings, recorded in the graph ([#29](https://github.com/git-rhizoid/rhizoid/pull/29)) **[BREAKING]** ([788dbd4])
- Cuttings release RELEASE-cut.N tags that bump pins, ordered by release then N ([#35](https://github.com/git-rhizoid/rhizoid/pull/35)) ([7358c36])
- Status reads a slice follower's own files as declared: a reason in [why] is current ([#38](https://github.com/git-rhizoid/rhizoid/pull/38)) ([5e0c0ae])
- Each pin's one mover is named on its edge (moved_by); bump now moves only its own ([#39](https://github.com/git-rhizoid/rhizoid/pull/39)) ([c29438b])
- One pin, one place: status names a second copy of a pin's tag name; bump refuses it ([#41](https://github.com/git-rhizoid/rhizoid/pull/41)) ([efc5331])
- Bump now --land lands each bump through the follower's checks; an hourly user timer runs it ([#43](https://github.com/git-rhizoid/rhizoid/pull/43)) ([8cbafb6])
- Pin-copies skips the files a follower marks rhizoid-records in its .gitattributes ([#45](https://github.com/git-rhizoid/rhizoid/pull/45)) ([51b7750])
- The graph covers a pin table whole; bump now ends 0 past a standing refusal ([#47](https://github.com/git-rhizoid/rhizoid/pull/47)) ([b0c2eea])
- Rhizoid check --graph says whether this version can read a graph, with no clones ([#49](https://github.com/git-rhizoid/rhizoid/pull/49)) ([4d4b876])


### Miscellaneous
- Release v0.1.0 ([#9](https://github.com/git-rhizoid/rhizoid/pull/9)) ([928f8e1])
- Release v0.1.1 ([#10](https://github.com/git-rhizoid/rhizoid/pull/10)) ([dbe7a85])
- Release v0.2.0 ([#14](https://github.com/git-rhizoid/rhizoid/pull/14)) ([eb0d679])
- Release v0.2.1 ([#16](https://github.com/git-rhizoid/rhizoid/pull/16)) ([3898cbe])
- Release v0.2.2 ([#18](https://github.com/git-rhizoid/rhizoid/pull/18)) ([a577486])
- Release v0.2.3 ([#21](https://github.com/git-rhizoid/rhizoid/pull/21)) ([bb2322b])
- Release v0.2.4 ([#24](https://github.com/git-rhizoid/rhizoid/pull/24)) ([514d7e7])
- Release v0.2.5 ([#26](https://github.com/git-rhizoid/rhizoid/pull/26)) ([606c795])
- Release v0.2.6 ([#28](https://github.com/git-rhizoid/rhizoid/pull/28)) ([9295128])
- Release v0.3.0 ([#30](https://github.com/git-rhizoid/rhizoid/pull/30)) ([d99ddaa])
- Release v0.3.1 ([#32](https://github.com/git-rhizoid/rhizoid/pull/32)) ([65721b8])
- Release v0.3.2 ([#34](https://github.com/git-rhizoid/rhizoid/pull/34)) ([49e671c])
- Release v0.3.3 ([#37](https://github.com/git-rhizoid/rhizoid/pull/37)) ([5420860])
- Release v0.3.4 ([#40](https://github.com/git-rhizoid/rhizoid/pull/40)) ([304411e])
- Release v0.3.5 ([#42](https://github.com/git-rhizoid/rhizoid/pull/42)) ([1bf27f2])
- Release v0.3.6 ([#44](https://github.com/git-rhizoid/rhizoid/pull/44)) ([c8ef70f])
- Release v0.3.7 ([#46](https://github.com/git-rhizoid/rhizoid/pull/46)) ([87dcca7])
- Release v0.3.8 ([#48](https://github.com/git-rhizoid/rhizoid/pull/48)) ([d54d49e])



## [0.3.8]


### Bug Fixes
- Status asks origin and the named releases source, not only the clone's own refs ([#17](https://github.com/git-rhizoid/rhizoid/pull/17)) ([5384f37])
- Send-back drafts: numbered past versions sent, replaced safely on a re-run ([#19](https://github.com/git-rhizoid/rhizoid/pull/19)) ([d485f9b])
- A tool names what its gate may change, committed with the pin ([#23](https://github.com/git-rhizoid/rhizoid/pull/23)) ([f99d220])
- An integration cutting tracks its releases source, and update pushes nothing for it ([#31](https://github.com/git-rhizoid/rhizoid/pull/31)) ([3a7ad52])
- A tool pin's key may have quoted parts, as a Cargo [patch."URL"] entry does ([#33](https://github.com/git-rhizoid/rhizoid/pull/33)) ([bd9e9ff])
- A tag origin moved is a tag-origin finding; a failed git call always says why ([#36](https://github.com/git-rhizoid/rhizoid/pull/36)) ([8963ccc])


### CI/CD
- Release as git tags and GitHub releases, not through crates.io ([#8](https://github.com/git-rhizoid/rhizoid/pull/8)) ([f00a451])


### Features
- Implement the boundary layer (manifest, CLI, ports) as a two-crate workspace ([#1](https://github.com/git-rhizoid/rhizoid/pull/1)) ([5f39def])
- Rhizoid status reads every edge of a repository graph, and agrees with graph-drift.sh ([#7](https://github.com/git-rhizoid/rhizoid/pull/7)) ([39845af])
- Rhizoid assemble merges a named list of branches onto its base and tags it ([#12](https://github.com/git-rhizoid/rhizoid/pull/12)) ([3e9efcb])
- Rhizoid status reads integration edges; assemble ends worktrees, reuses unchanged tags, stays general ([#13](https://github.com/git-rhizoid/rhizoid/pull/13)) **[BREAKING]** ([bc3928d])
- Rhizoid send-back makes a branch a series version for its upstream ([#15](https://github.com/git-rhizoid/rhizoid/pull/15)) ([d7158a9])
- Rhizoid bump keeps every pin in one place and bumps tool pins on branches ([#22](https://github.com/git-rhizoid/rhizoid/pull/22)) ([de65654])
- Rhizoid follow lays a slice exactly as idealkb's follow.sh does ([#25](https://github.com/git-rhizoid/rhizoid/pull/25)) ([2daaf9a])
- Bump now moves slice pins through follow, on a branch, gated ([#27](https://github.com/git-rhizoid/rhizoid/pull/27)) ([7356a99])
- Rhizcut takes and keeps cuttings, recorded in the graph ([#29](https://github.com/git-rhizoid/rhizoid/pull/29)) **[BREAKING]** ([788dbd4])
- Cuttings release RELEASE-cut.N tags that bump pins, ordered by release then N ([#35](https://github.com/git-rhizoid/rhizoid/pull/35)) ([7358c36])
- Status reads a slice follower's own files as declared: a reason in [why] is current ([#38](https://github.com/git-rhizoid/rhizoid/pull/38)) ([5e0c0ae])
- Each pin's one mover is named on its edge (moved_by); bump now moves only its own ([#39](https://github.com/git-rhizoid/rhizoid/pull/39)) ([c29438b])
- One pin, one place: status names a second copy of a pin's tag name; bump refuses it ([#41](https://github.com/git-rhizoid/rhizoid/pull/41)) ([efc5331])
- Bump now --land lands each bump through the follower's checks; an hourly user timer runs it ([#43](https://github.com/git-rhizoid/rhizoid/pull/43)) ([8cbafb6])
- Pin-copies skips the files a follower marks rhizoid-records in its .gitattributes ([#45](https://github.com/git-rhizoid/rhizoid/pull/45)) ([51b7750])
- The graph covers a pin table whole; bump now ends 0 past a standing refusal ([#47](https://github.com/git-rhizoid/rhizoid/pull/47)) ([b0c2eea])


### Miscellaneous
- Release v0.1.0 ([#9](https://github.com/git-rhizoid/rhizoid/pull/9)) ([928f8e1])
- Release v0.1.1 ([#10](https://github.com/git-rhizoid/rhizoid/pull/10)) ([dbe7a85])
- Release v0.2.0 ([#14](https://github.com/git-rhizoid/rhizoid/pull/14)) ([eb0d679])
- Release v0.2.1 ([#16](https://github.com/git-rhizoid/rhizoid/pull/16)) ([3898cbe])
- Release v0.2.2 ([#18](https://github.com/git-rhizoid/rhizoid/pull/18)) ([a577486])
- Release v0.2.3 ([#21](https://github.com/git-rhizoid/rhizoid/pull/21)) ([bb2322b])
- Release v0.2.4 ([#24](https://github.com/git-rhizoid/rhizoid/pull/24)) ([514d7e7])
- Release v0.2.5 ([#26](https://github.com/git-rhizoid/rhizoid/pull/26)) ([606c795])
- Release v0.2.6 ([#28](https://github.com/git-rhizoid/rhizoid/pull/28)) ([9295128])
- Release v0.3.0 ([#30](https://github.com/git-rhizoid/rhizoid/pull/30)) ([d99ddaa])
- Release v0.3.1 ([#32](https://github.com/git-rhizoid/rhizoid/pull/32)) ([65721b8])
- Release v0.3.2 ([#34](https://github.com/git-rhizoid/rhizoid/pull/34)) ([49e671c])
- Release v0.3.3 ([#37](https://github.com/git-rhizoid/rhizoid/pull/37)) ([5420860])
- Release v0.3.4 ([#40](https://github.com/git-rhizoid/rhizoid/pull/40)) ([304411e])
- Release v0.3.5 ([#42](https://github.com/git-rhizoid/rhizoid/pull/42)) ([1bf27f2])
- Release v0.3.6 ([#44](https://github.com/git-rhizoid/rhizoid/pull/44)) ([c8ef70f])
- Release v0.3.7 ([#46](https://github.com/git-rhizoid/rhizoid/pull/46)) ([87dcca7])



## [0.3.7]


### Bug Fixes
- Status asks origin and the named releases source, not only the clone's own refs ([#17](https://github.com/git-rhizoid/rhizoid/pull/17)) ([5384f37])
- Send-back drafts: numbered past versions sent, replaced safely on a re-run ([#19](https://github.com/git-rhizoid/rhizoid/pull/19)) ([d485f9b])
- A tool names what its gate may change, committed with the pin ([#23](https://github.com/git-rhizoid/rhizoid/pull/23)) ([f99d220])
- An integration cutting tracks its releases source, and update pushes nothing for it ([#31](https://github.com/git-rhizoid/rhizoid/pull/31)) ([3a7ad52])
- A tool pin's key may have quoted parts, as a Cargo [patch."URL"] entry does ([#33](https://github.com/git-rhizoid/rhizoid/pull/33)) ([bd9e9ff])
- A tag origin moved is a tag-origin finding; a failed git call always says why ([#36](https://github.com/git-rhizoid/rhizoid/pull/36)) ([8963ccc])


### CI/CD
- Release as git tags and GitHub releases, not through crates.io ([#8](https://github.com/git-rhizoid/rhizoid/pull/8)) ([f00a451])


### Features
- Implement the boundary layer (manifest, CLI, ports) as a two-crate workspace ([#1](https://github.com/git-rhizoid/rhizoid/pull/1)) ([5f39def])
- Rhizoid status reads every edge of a repository graph, and agrees with graph-drift.sh ([#7](https://github.com/git-rhizoid/rhizoid/pull/7)) ([39845af])
- Rhizoid assemble merges a named list of branches onto its base and tags it ([#12](https://github.com/git-rhizoid/rhizoid/pull/12)) ([3e9efcb])
- Rhizoid status reads integration edges; assemble ends worktrees, reuses unchanged tags, stays general ([#13](https://github.com/git-rhizoid/rhizoid/pull/13)) **[BREAKING]** ([bc3928d])
- Rhizoid send-back makes a branch a series version for its upstream ([#15](https://github.com/git-rhizoid/rhizoid/pull/15)) ([d7158a9])
- Rhizoid bump keeps every pin in one place and bumps tool pins on branches ([#22](https://github.com/git-rhizoid/rhizoid/pull/22)) ([de65654])
- Rhizoid follow lays a slice exactly as idealkb's follow.sh does ([#25](https://github.com/git-rhizoid/rhizoid/pull/25)) ([2daaf9a])
- Bump now moves slice pins through follow, on a branch, gated ([#27](https://github.com/git-rhizoid/rhizoid/pull/27)) ([7356a99])
- Rhizcut takes and keeps cuttings, recorded in the graph ([#29](https://github.com/git-rhizoid/rhizoid/pull/29)) **[BREAKING]** ([788dbd4])
- Cuttings release RELEASE-cut.N tags that bump pins, ordered by release then N ([#35](https://github.com/git-rhizoid/rhizoid/pull/35)) ([7358c36])
- Status reads a slice follower's own files as declared: a reason in [why] is current ([#38](https://github.com/git-rhizoid/rhizoid/pull/38)) ([5e0c0ae])
- Each pin's one mover is named on its edge (moved_by); bump now moves only its own ([#39](https://github.com/git-rhizoid/rhizoid/pull/39)) ([c29438b])
- One pin, one place: status names a second copy of a pin's tag name; bump refuses it ([#41](https://github.com/git-rhizoid/rhizoid/pull/41)) ([efc5331])
- Bump now --land lands each bump through the follower's checks; an hourly user timer runs it ([#43](https://github.com/git-rhizoid/rhizoid/pull/43)) ([8cbafb6])
- Pin-copies skips the files a follower marks rhizoid-records in its .gitattributes ([#45](https://github.com/git-rhizoid/rhizoid/pull/45)) ([51b7750])


### Miscellaneous
- Release v0.1.0 ([#9](https://github.com/git-rhizoid/rhizoid/pull/9)) ([928f8e1])
- Release v0.1.1 ([#10](https://github.com/git-rhizoid/rhizoid/pull/10)) ([dbe7a85])
- Release v0.2.0 ([#14](https://github.com/git-rhizoid/rhizoid/pull/14)) ([eb0d679])
- Release v0.2.1 ([#16](https://github.com/git-rhizoid/rhizoid/pull/16)) ([3898cbe])
- Release v0.2.2 ([#18](https://github.com/git-rhizoid/rhizoid/pull/18)) ([a577486])
- Release v0.2.3 ([#21](https://github.com/git-rhizoid/rhizoid/pull/21)) ([bb2322b])
- Release v0.2.4 ([#24](https://github.com/git-rhizoid/rhizoid/pull/24)) ([514d7e7])
- Release v0.2.5 ([#26](https://github.com/git-rhizoid/rhizoid/pull/26)) ([606c795])
- Release v0.2.6 ([#28](https://github.com/git-rhizoid/rhizoid/pull/28)) ([9295128])
- Release v0.3.0 ([#30](https://github.com/git-rhizoid/rhizoid/pull/30)) ([d99ddaa])
- Release v0.3.1 ([#32](https://github.com/git-rhizoid/rhizoid/pull/32)) ([65721b8])
- Release v0.3.2 ([#34](https://github.com/git-rhizoid/rhizoid/pull/34)) ([49e671c])
- Release v0.3.3 ([#37](https://github.com/git-rhizoid/rhizoid/pull/37)) ([5420860])
- Release v0.3.4 ([#40](https://github.com/git-rhizoid/rhizoid/pull/40)) ([304411e])
- Release v0.3.5 ([#42](https://github.com/git-rhizoid/rhizoid/pull/42)) ([1bf27f2])
- Release v0.3.6 ([#44](https://github.com/git-rhizoid/rhizoid/pull/44)) ([c8ef70f])



## [0.3.6]


### Bug Fixes
- Status asks origin and the named releases source, not only the clone's own refs ([#17](https://github.com/git-rhizoid/rhizoid/pull/17)) ([5384f37])
- Send-back drafts: numbered past versions sent, replaced safely on a re-run ([#19](https://github.com/git-rhizoid/rhizoid/pull/19)) ([d485f9b])
- A tool names what its gate may change, committed with the pin ([#23](https://github.com/git-rhizoid/rhizoid/pull/23)) ([f99d220])
- An integration cutting tracks its releases source, and update pushes nothing for it ([#31](https://github.com/git-rhizoid/rhizoid/pull/31)) ([3a7ad52])
- A tool pin's key may have quoted parts, as a Cargo [patch."URL"] entry does ([#33](https://github.com/git-rhizoid/rhizoid/pull/33)) ([bd9e9ff])
- A tag origin moved is a tag-origin finding; a failed git call always says why ([#36](https://github.com/git-rhizoid/rhizoid/pull/36)) ([8963ccc])


### CI/CD
- Release as git tags and GitHub releases, not through crates.io ([#8](https://github.com/git-rhizoid/rhizoid/pull/8)) ([f00a451])


### Features
- Implement the boundary layer (manifest, CLI, ports) as a two-crate workspace ([#1](https://github.com/git-rhizoid/rhizoid/pull/1)) ([5f39def])
- Rhizoid status reads every edge of a repository graph, and agrees with graph-drift.sh ([#7](https://github.com/git-rhizoid/rhizoid/pull/7)) ([39845af])
- Rhizoid assemble merges a named list of branches onto its base and tags it ([#12](https://github.com/git-rhizoid/rhizoid/pull/12)) ([3e9efcb])
- Rhizoid status reads integration edges; assemble ends worktrees, reuses unchanged tags, stays general ([#13](https://github.com/git-rhizoid/rhizoid/pull/13)) **[BREAKING]** ([bc3928d])
- Rhizoid send-back makes a branch a series version for its upstream ([#15](https://github.com/git-rhizoid/rhizoid/pull/15)) ([d7158a9])
- Rhizoid bump keeps every pin in one place and bumps tool pins on branches ([#22](https://github.com/git-rhizoid/rhizoid/pull/22)) ([de65654])
- Rhizoid follow lays a slice exactly as idealkb's follow.sh does ([#25](https://github.com/git-rhizoid/rhizoid/pull/25)) ([2daaf9a])
- Bump now moves slice pins through follow, on a branch, gated ([#27](https://github.com/git-rhizoid/rhizoid/pull/27)) ([7356a99])
- Rhizcut takes and keeps cuttings, recorded in the graph ([#29](https://github.com/git-rhizoid/rhizoid/pull/29)) **[BREAKING]** ([788dbd4])
- Cuttings release RELEASE-cut.N tags that bump pins, ordered by release then N ([#35](https://github.com/git-rhizoid/rhizoid/pull/35)) ([7358c36])
- Status reads a slice follower's own files as declared: a reason in [why] is current ([#38](https://github.com/git-rhizoid/rhizoid/pull/38)) ([5e0c0ae])
- Each pin's one mover is named on its edge (moved_by); bump now moves only its own ([#39](https://github.com/git-rhizoid/rhizoid/pull/39)) ([c29438b])
- One pin, one place: status names a second copy of a pin's tag name; bump refuses it ([#41](https://github.com/git-rhizoid/rhizoid/pull/41)) ([efc5331])
- Bump now --land lands each bump through the follower's checks; an hourly user timer runs it ([#43](https://github.com/git-rhizoid/rhizoid/pull/43)) ([8cbafb6])


### Miscellaneous
- Release v0.1.0 ([#9](https://github.com/git-rhizoid/rhizoid/pull/9)) ([928f8e1])
- Release v0.1.1 ([#10](https://github.com/git-rhizoid/rhizoid/pull/10)) ([dbe7a85])
- Release v0.2.0 ([#14](https://github.com/git-rhizoid/rhizoid/pull/14)) ([eb0d679])
- Release v0.2.1 ([#16](https://github.com/git-rhizoid/rhizoid/pull/16)) ([3898cbe])
- Release v0.2.2 ([#18](https://github.com/git-rhizoid/rhizoid/pull/18)) ([a577486])
- Release v0.2.3 ([#21](https://github.com/git-rhizoid/rhizoid/pull/21)) ([bb2322b])
- Release v0.2.4 ([#24](https://github.com/git-rhizoid/rhizoid/pull/24)) ([514d7e7])
- Release v0.2.5 ([#26](https://github.com/git-rhizoid/rhizoid/pull/26)) ([606c795])
- Release v0.2.6 ([#28](https://github.com/git-rhizoid/rhizoid/pull/28)) ([9295128])
- Release v0.3.0 ([#30](https://github.com/git-rhizoid/rhizoid/pull/30)) ([d99ddaa])
- Release v0.3.1 ([#32](https://github.com/git-rhizoid/rhizoid/pull/32)) ([65721b8])
- Release v0.3.2 ([#34](https://github.com/git-rhizoid/rhizoid/pull/34)) ([49e671c])
- Release v0.3.3 ([#37](https://github.com/git-rhizoid/rhizoid/pull/37)) ([5420860])
- Release v0.3.4 ([#40](https://github.com/git-rhizoid/rhizoid/pull/40)) ([304411e])
- Release v0.3.5 ([#42](https://github.com/git-rhizoid/rhizoid/pull/42)) ([1bf27f2])



## [0.3.5]


### Bug Fixes
- Status asks origin and the named releases source, not only the clone's own refs ([#17](https://github.com/git-rhizoid/rhizoid/pull/17)) ([5384f37])
- Send-back drafts: numbered past versions sent, replaced safely on a re-run ([#19](https://github.com/git-rhizoid/rhizoid/pull/19)) ([d485f9b])
- A tool names what its gate may change, committed with the pin ([#23](https://github.com/git-rhizoid/rhizoid/pull/23)) ([f99d220])
- An integration cutting tracks its releases source, and update pushes nothing for it ([#31](https://github.com/git-rhizoid/rhizoid/pull/31)) ([3a7ad52])
- A tool pin's key may have quoted parts, as a Cargo [patch."URL"] entry does ([#33](https://github.com/git-rhizoid/rhizoid/pull/33)) ([bd9e9ff])
- A tag origin moved is a tag-origin finding; a failed git call always says why ([#36](https://github.com/git-rhizoid/rhizoid/pull/36)) ([8963ccc])


### CI/CD
- Release as git tags and GitHub releases, not through crates.io ([#8](https://github.com/git-rhizoid/rhizoid/pull/8)) ([f00a451])


### Features
- Implement the boundary layer (manifest, CLI, ports) as a two-crate workspace ([#1](https://github.com/git-rhizoid/rhizoid/pull/1)) ([5f39def])
- Rhizoid status reads every edge of a repository graph, and agrees with graph-drift.sh ([#7](https://github.com/git-rhizoid/rhizoid/pull/7)) ([39845af])
- Rhizoid assemble merges a named list of branches onto its base and tags it ([#12](https://github.com/git-rhizoid/rhizoid/pull/12)) ([3e9efcb])
- Rhizoid status reads integration edges; assemble ends worktrees, reuses unchanged tags, stays general ([#13](https://github.com/git-rhizoid/rhizoid/pull/13)) **[BREAKING]** ([bc3928d])
- Rhizoid send-back makes a branch a series version for its upstream ([#15](https://github.com/git-rhizoid/rhizoid/pull/15)) ([d7158a9])
- Rhizoid bump keeps every pin in one place and bumps tool pins on branches ([#22](https://github.com/git-rhizoid/rhizoid/pull/22)) ([de65654])
- Rhizoid follow lays a slice exactly as idealkb's follow.sh does ([#25](https://github.com/git-rhizoid/rhizoid/pull/25)) ([2daaf9a])
- Bump now moves slice pins through follow, on a branch, gated ([#27](https://github.com/git-rhizoid/rhizoid/pull/27)) ([7356a99])
- Rhizcut takes and keeps cuttings, recorded in the graph ([#29](https://github.com/git-rhizoid/rhizoid/pull/29)) **[BREAKING]** ([788dbd4])
- Cuttings release RELEASE-cut.N tags that bump pins, ordered by release then N ([#35](https://github.com/git-rhizoid/rhizoid/pull/35)) ([7358c36])
- Status reads a slice follower's own files as declared: a reason in [why] is current ([#38](https://github.com/git-rhizoid/rhizoid/pull/38)) ([5e0c0ae])
- Each pin's one mover is named on its edge (moved_by); bump now moves only its own ([#39](https://github.com/git-rhizoid/rhizoid/pull/39)) ([c29438b])
- One pin, one place: status names a second copy of a pin's tag name; bump refuses it ([#41](https://github.com/git-rhizoid/rhizoid/pull/41)) ([efc5331])


### Miscellaneous
- Release v0.1.0 ([#9](https://github.com/git-rhizoid/rhizoid/pull/9)) ([928f8e1])
- Release v0.1.1 ([#10](https://github.com/git-rhizoid/rhizoid/pull/10)) ([dbe7a85])
- Release v0.2.0 ([#14](https://github.com/git-rhizoid/rhizoid/pull/14)) ([eb0d679])
- Release v0.2.1 ([#16](https://github.com/git-rhizoid/rhizoid/pull/16)) ([3898cbe])
- Release v0.2.2 ([#18](https://github.com/git-rhizoid/rhizoid/pull/18)) ([a577486])
- Release v0.2.3 ([#21](https://github.com/git-rhizoid/rhizoid/pull/21)) ([bb2322b])
- Release v0.2.4 ([#24](https://github.com/git-rhizoid/rhizoid/pull/24)) ([514d7e7])
- Release v0.2.5 ([#26](https://github.com/git-rhizoid/rhizoid/pull/26)) ([606c795])
- Release v0.2.6 ([#28](https://github.com/git-rhizoid/rhizoid/pull/28)) ([9295128])
- Release v0.3.0 ([#30](https://github.com/git-rhizoid/rhizoid/pull/30)) ([d99ddaa])
- Release v0.3.1 ([#32](https://github.com/git-rhizoid/rhizoid/pull/32)) ([65721b8])
- Release v0.3.2 ([#34](https://github.com/git-rhizoid/rhizoid/pull/34)) ([49e671c])
- Release v0.3.3 ([#37](https://github.com/git-rhizoid/rhizoid/pull/37)) ([5420860])
- Release v0.3.4 ([#40](https://github.com/git-rhizoid/rhizoid/pull/40)) ([304411e])



## [0.3.4]


### Bug Fixes
- Status asks origin and the named releases source, not only the clone's own refs ([#17](https://github.com/git-rhizoid/rhizoid/pull/17)) ([5384f37])
- Send-back drafts: numbered past versions sent, replaced safely on a re-run ([#19](https://github.com/git-rhizoid/rhizoid/pull/19)) ([d485f9b])
- A tool names what its gate may change, committed with the pin ([#23](https://github.com/git-rhizoid/rhizoid/pull/23)) ([f99d220])
- An integration cutting tracks its releases source, and update pushes nothing for it ([#31](https://github.com/git-rhizoid/rhizoid/pull/31)) ([3a7ad52])
- A tool pin's key may have quoted parts, as a Cargo [patch."URL"] entry does ([#33](https://github.com/git-rhizoid/rhizoid/pull/33)) ([bd9e9ff])
- A tag origin moved is a tag-origin finding; a failed git call always says why ([#36](https://github.com/git-rhizoid/rhizoid/pull/36)) ([8963ccc])


### CI/CD
- Release as git tags and GitHub releases, not through crates.io ([#8](https://github.com/git-rhizoid/rhizoid/pull/8)) ([f00a451])


### Features
- Implement the boundary layer (manifest, CLI, ports) as a two-crate workspace ([#1](https://github.com/git-rhizoid/rhizoid/pull/1)) ([5f39def])
- Rhizoid status reads every edge of a repository graph, and agrees with graph-drift.sh ([#7](https://github.com/git-rhizoid/rhizoid/pull/7)) ([39845af])
- Rhizoid assemble merges a named list of branches onto its base and tags it ([#12](https://github.com/git-rhizoid/rhizoid/pull/12)) ([3e9efcb])
- Rhizoid status reads integration edges; assemble ends worktrees, reuses unchanged tags, stays general ([#13](https://github.com/git-rhizoid/rhizoid/pull/13)) **[BREAKING]** ([bc3928d])
- Rhizoid send-back makes a branch a series version for its upstream ([#15](https://github.com/git-rhizoid/rhizoid/pull/15)) ([d7158a9])
- Rhizoid bump keeps every pin in one place and bumps tool pins on branches ([#22](https://github.com/git-rhizoid/rhizoid/pull/22)) ([de65654])
- Rhizoid follow lays a slice exactly as idealkb's follow.sh does ([#25](https://github.com/git-rhizoid/rhizoid/pull/25)) ([2daaf9a])
- Bump now moves slice pins through follow, on a branch, gated ([#27](https://github.com/git-rhizoid/rhizoid/pull/27)) ([7356a99])
- Rhizcut takes and keeps cuttings, recorded in the graph ([#29](https://github.com/git-rhizoid/rhizoid/pull/29)) **[BREAKING]** ([788dbd4])
- Cuttings release RELEASE-cut.N tags that bump pins, ordered by release then N ([#35](https://github.com/git-rhizoid/rhizoid/pull/35)) ([7358c36])
- Status reads a slice follower's own files as declared: a reason in [why] is current ([#38](https://github.com/git-rhizoid/rhizoid/pull/38)) ([5e0c0ae])
- Each pin's one mover is named on its edge (moved_by); bump now moves only its own ([#39](https://github.com/git-rhizoid/rhizoid/pull/39)) ([c29438b])


### Miscellaneous
- Release v0.1.0 ([#9](https://github.com/git-rhizoid/rhizoid/pull/9)) ([928f8e1])
- Release v0.1.1 ([#10](https://github.com/git-rhizoid/rhizoid/pull/10)) ([dbe7a85])
- Release v0.2.0 ([#14](https://github.com/git-rhizoid/rhizoid/pull/14)) ([eb0d679])
- Release v0.2.1 ([#16](https://github.com/git-rhizoid/rhizoid/pull/16)) ([3898cbe])
- Release v0.2.2 ([#18](https://github.com/git-rhizoid/rhizoid/pull/18)) ([a577486])
- Release v0.2.3 ([#21](https://github.com/git-rhizoid/rhizoid/pull/21)) ([bb2322b])
- Release v0.2.4 ([#24](https://github.com/git-rhizoid/rhizoid/pull/24)) ([514d7e7])
- Release v0.2.5 ([#26](https://github.com/git-rhizoid/rhizoid/pull/26)) ([606c795])
- Release v0.2.6 ([#28](https://github.com/git-rhizoid/rhizoid/pull/28)) ([9295128])
- Release v0.3.0 ([#30](https://github.com/git-rhizoid/rhizoid/pull/30)) ([d99ddaa])
- Release v0.3.1 ([#32](https://github.com/git-rhizoid/rhizoid/pull/32)) ([65721b8])
- Release v0.3.2 ([#34](https://github.com/git-rhizoid/rhizoid/pull/34)) ([49e671c])
- Release v0.3.3 ([#37](https://github.com/git-rhizoid/rhizoid/pull/37)) ([5420860])



## [0.3.3]


### Bug Fixes
- Status asks origin and the named releases source, not only the clone's own refs ([#17](https://github.com/git-rhizoid/rhizoid/pull/17)) ([5384f37])
- Send-back drafts: numbered past versions sent, replaced safely on a re-run ([#19](https://github.com/git-rhizoid/rhizoid/pull/19)) ([d485f9b])
- A tool names what its gate may change, committed with the pin ([#23](https://github.com/git-rhizoid/rhizoid/pull/23)) ([f99d220])
- An integration cutting tracks its releases source, and update pushes nothing for it ([#31](https://github.com/git-rhizoid/rhizoid/pull/31)) ([3a7ad52])
- A tool pin's key may have quoted parts, as a Cargo [patch."URL"] entry does ([#33](https://github.com/git-rhizoid/rhizoid/pull/33)) ([bd9e9ff])
- A tag origin moved is a tag-origin finding; a failed git call always says why ([#36](https://github.com/git-rhizoid/rhizoid/pull/36)) ([8963ccc])


### CI/CD
- Release as git tags and GitHub releases, not through crates.io ([#8](https://github.com/git-rhizoid/rhizoid/pull/8)) ([f00a451])


### Features
- Implement the boundary layer (manifest, CLI, ports) as a two-crate workspace ([#1](https://github.com/git-rhizoid/rhizoid/pull/1)) ([5f39def])
- Rhizoid status reads every edge of a repository graph, and agrees with graph-drift.sh ([#7](https://github.com/git-rhizoid/rhizoid/pull/7)) ([39845af])
- Rhizoid assemble merges a named list of branches onto its base and tags it ([#12](https://github.com/git-rhizoid/rhizoid/pull/12)) ([3e9efcb])
- Rhizoid status reads integration edges; assemble ends worktrees, reuses unchanged tags, stays general ([#13](https://github.com/git-rhizoid/rhizoid/pull/13)) **[BREAKING]** ([bc3928d])
- Rhizoid send-back makes a branch a series version for its upstream ([#15](https://github.com/git-rhizoid/rhizoid/pull/15)) ([d7158a9])
- Rhizoid bump keeps every pin in one place and bumps tool pins on branches ([#22](https://github.com/git-rhizoid/rhizoid/pull/22)) ([de65654])
- Rhizoid follow lays a slice exactly as idealkb's follow.sh does ([#25](https://github.com/git-rhizoid/rhizoid/pull/25)) ([2daaf9a])
- Bump now moves slice pins through follow, on a branch, gated ([#27](https://github.com/git-rhizoid/rhizoid/pull/27)) ([7356a99])
- Rhizcut takes and keeps cuttings, recorded in the graph ([#29](https://github.com/git-rhizoid/rhizoid/pull/29)) **[BREAKING]** ([788dbd4])
- Cuttings release RELEASE-cut.N tags that bump pins, ordered by release then N ([#35](https://github.com/git-rhizoid/rhizoid/pull/35)) ([7358c36])
- Status reads a slice follower's own files as declared: a reason in [why] is current ([#38](https://github.com/git-rhizoid/rhizoid/pull/38)) ([5e0c0ae])


### Miscellaneous
- Release v0.1.0 ([#9](https://github.com/git-rhizoid/rhizoid/pull/9)) ([928f8e1])
- Release v0.1.1 ([#10](https://github.com/git-rhizoid/rhizoid/pull/10)) ([dbe7a85])
- Release v0.2.0 ([#14](https://github.com/git-rhizoid/rhizoid/pull/14)) ([eb0d679])
- Release v0.2.1 ([#16](https://github.com/git-rhizoid/rhizoid/pull/16)) ([3898cbe])
- Release v0.2.2 ([#18](https://github.com/git-rhizoid/rhizoid/pull/18)) ([a577486])
- Release v0.2.3 ([#21](https://github.com/git-rhizoid/rhizoid/pull/21)) ([bb2322b])
- Release v0.2.4 ([#24](https://github.com/git-rhizoid/rhizoid/pull/24)) ([514d7e7])
- Release v0.2.5 ([#26](https://github.com/git-rhizoid/rhizoid/pull/26)) ([606c795])
- Release v0.2.6 ([#28](https://github.com/git-rhizoid/rhizoid/pull/28)) ([9295128])
- Release v0.3.0 ([#30](https://github.com/git-rhizoid/rhizoid/pull/30)) ([d99ddaa])
- Release v0.3.1 ([#32](https://github.com/git-rhizoid/rhizoid/pull/32)) ([65721b8])
- Release v0.3.2 ([#34](https://github.com/git-rhizoid/rhizoid/pull/34)) ([49e671c])



## [0.3.2]


### Bug Fixes
- Status asks origin and the named releases source, not only the clone's own refs ([#17](https://github.com/git-rhizoid/rhizoid/pull/17)) ([5384f37])
- Send-back drafts: numbered past versions sent, replaced safely on a re-run ([#19](https://github.com/git-rhizoid/rhizoid/pull/19)) ([d485f9b])
- A tool names what its gate may change, committed with the pin ([#23](https://github.com/git-rhizoid/rhizoid/pull/23)) ([f99d220])
- An integration cutting tracks its releases source, and update pushes nothing for it ([#31](https://github.com/git-rhizoid/rhizoid/pull/31)) ([3a7ad52])
- A tool pin's key may have quoted parts, as a Cargo [patch."URL"] entry does ([#33](https://github.com/git-rhizoid/rhizoid/pull/33)) ([bd9e9ff])


### CI/CD
- Release as git tags and GitHub releases, not through crates.io ([#8](https://github.com/git-rhizoid/rhizoid/pull/8)) ([f00a451])


### Features
- Implement the boundary layer (manifest, CLI, ports) as a two-crate workspace ([#1](https://github.com/git-rhizoid/rhizoid/pull/1)) ([5f39def])
- Rhizoid status reads every edge of a repository graph, and agrees with graph-drift.sh ([#7](https://github.com/git-rhizoid/rhizoid/pull/7)) ([39845af])
- Rhizoid assemble merges a named list of branches onto its base and tags it ([#12](https://github.com/git-rhizoid/rhizoid/pull/12)) ([3e9efcb])
- Rhizoid status reads integration edges; assemble ends worktrees, reuses unchanged tags, stays general ([#13](https://github.com/git-rhizoid/rhizoid/pull/13)) **[BREAKING]** ([bc3928d])
- Rhizoid send-back makes a branch a series version for its upstream ([#15](https://github.com/git-rhizoid/rhizoid/pull/15)) ([d7158a9])
- Rhizoid bump keeps every pin in one place and bumps tool pins on branches ([#22](https://github.com/git-rhizoid/rhizoid/pull/22)) ([de65654])
- Rhizoid follow lays a slice exactly as idealkb's follow.sh does ([#25](https://github.com/git-rhizoid/rhizoid/pull/25)) ([2daaf9a])
- Bump now moves slice pins through follow, on a branch, gated ([#27](https://github.com/git-rhizoid/rhizoid/pull/27)) ([7356a99])
- Rhizcut takes and keeps cuttings, recorded in the graph ([#29](https://github.com/git-rhizoid/rhizoid/pull/29)) **[BREAKING]** ([788dbd4])
- Cuttings release RELEASE-cut.N tags that bump pins, ordered by release then N ([#35](https://github.com/git-rhizoid/rhizoid/pull/35)) ([7358c36])


### Miscellaneous
- Release v0.1.0 ([#9](https://github.com/git-rhizoid/rhizoid/pull/9)) ([928f8e1])
- Release v0.1.1 ([#10](https://github.com/git-rhizoid/rhizoid/pull/10)) ([dbe7a85])
- Release v0.2.0 ([#14](https://github.com/git-rhizoid/rhizoid/pull/14)) ([eb0d679])
- Release v0.2.1 ([#16](https://github.com/git-rhizoid/rhizoid/pull/16)) ([3898cbe])
- Release v0.2.2 ([#18](https://github.com/git-rhizoid/rhizoid/pull/18)) ([a577486])
- Release v0.2.3 ([#21](https://github.com/git-rhizoid/rhizoid/pull/21)) ([bb2322b])
- Release v0.2.4 ([#24](https://github.com/git-rhizoid/rhizoid/pull/24)) ([514d7e7])
- Release v0.2.5 ([#26](https://github.com/git-rhizoid/rhizoid/pull/26)) ([606c795])
- Release v0.2.6 ([#28](https://github.com/git-rhizoid/rhizoid/pull/28)) ([9295128])
- Release v0.3.0 ([#30](https://github.com/git-rhizoid/rhizoid/pull/30)) ([d99ddaa])
- Release v0.3.1 ([#32](https://github.com/git-rhizoid/rhizoid/pull/32)) ([65721b8])



## [0.3.1]


### Bug Fixes
- Status asks origin and the named releases source, not only the clone's own refs ([#17](https://github.com/git-rhizoid/rhizoid/pull/17)) ([5384f37])
- Send-back drafts: numbered past versions sent, replaced safely on a re-run ([#19](https://github.com/git-rhizoid/rhizoid/pull/19)) ([d485f9b])
- A tool names what its gate may change, committed with the pin ([#23](https://github.com/git-rhizoid/rhizoid/pull/23)) ([f99d220])
- An integration cutting tracks its releases source, and update pushes nothing for it ([#31](https://github.com/git-rhizoid/rhizoid/pull/31)) ([3a7ad52])


### CI/CD
- Release as git tags and GitHub releases, not through crates.io ([#8](https://github.com/git-rhizoid/rhizoid/pull/8)) ([f00a451])


### Features
- Implement the boundary layer (manifest, CLI, ports) as a two-crate workspace ([#1](https://github.com/git-rhizoid/rhizoid/pull/1)) ([5f39def])
- Rhizoid status reads every edge of a repository graph, and agrees with graph-drift.sh ([#7](https://github.com/git-rhizoid/rhizoid/pull/7)) ([39845af])
- Rhizoid assemble merges a named list of branches onto its base and tags it ([#12](https://github.com/git-rhizoid/rhizoid/pull/12)) ([3e9efcb])
- Rhizoid status reads integration edges; assemble ends worktrees, reuses unchanged tags, stays general ([#13](https://github.com/git-rhizoid/rhizoid/pull/13)) **[BREAKING]** ([bc3928d])
- Rhizoid send-back makes a branch a series version for its upstream ([#15](https://github.com/git-rhizoid/rhizoid/pull/15)) ([d7158a9])
- Rhizoid bump keeps every pin in one place and bumps tool pins on branches ([#22](https://github.com/git-rhizoid/rhizoid/pull/22)) ([de65654])
- Rhizoid follow lays a slice exactly as idealkb's follow.sh does ([#25](https://github.com/git-rhizoid/rhizoid/pull/25)) ([2daaf9a])
- Bump now moves slice pins through follow, on a branch, gated ([#27](https://github.com/git-rhizoid/rhizoid/pull/27)) ([7356a99])
- Rhizcut takes and keeps cuttings, recorded in the graph ([#29](https://github.com/git-rhizoid/rhizoid/pull/29)) **[BREAKING]** ([788dbd4])


### Miscellaneous
- Release v0.1.0 ([#9](https://github.com/git-rhizoid/rhizoid/pull/9)) ([928f8e1])
- Release v0.1.1 ([#10](https://github.com/git-rhizoid/rhizoid/pull/10)) ([dbe7a85])
- Release v0.2.0 ([#14](https://github.com/git-rhizoid/rhizoid/pull/14)) ([eb0d679])
- Release v0.2.1 ([#16](https://github.com/git-rhizoid/rhizoid/pull/16)) ([3898cbe])
- Release v0.2.2 ([#18](https://github.com/git-rhizoid/rhizoid/pull/18)) ([a577486])
- Release v0.2.3 ([#21](https://github.com/git-rhizoid/rhizoid/pull/21)) ([bb2322b])
- Release v0.2.4 ([#24](https://github.com/git-rhizoid/rhizoid/pull/24)) ([514d7e7])
- Release v0.2.5 ([#26](https://github.com/git-rhizoid/rhizoid/pull/26)) ([606c795])
- Release v0.2.6 ([#28](https://github.com/git-rhizoid/rhizoid/pull/28)) ([9295128])
- Release v0.3.0 ([#30](https://github.com/git-rhizoid/rhizoid/pull/30)) ([d99ddaa])



## [0.3.0]


### Bug Fixes
- Status asks origin and the named releases source, not only the clone's own refs ([#17](https://github.com/git-rhizoid/rhizoid/pull/17)) ([5384f37])
- Send-back drafts: numbered past versions sent, replaced safely on a re-run ([#19](https://github.com/git-rhizoid/rhizoid/pull/19)) ([d485f9b])
- A tool names what its gate may change, committed with the pin ([#23](https://github.com/git-rhizoid/rhizoid/pull/23)) ([f99d220])


### CI/CD
- Release as git tags and GitHub releases, not through crates.io ([#8](https://github.com/git-rhizoid/rhizoid/pull/8)) ([f00a451])


### Features
- Implement the boundary layer (manifest, CLI, ports) as a two-crate workspace ([#1](https://github.com/git-rhizoid/rhizoid/pull/1)) ([5f39def])
- Rhizoid status reads every edge of a repository graph, and agrees with graph-drift.sh ([#7](https://github.com/git-rhizoid/rhizoid/pull/7)) ([39845af])
- Rhizoid assemble merges a named list of branches onto its base and tags it ([#12](https://github.com/git-rhizoid/rhizoid/pull/12)) ([3e9efcb])
- Rhizoid status reads integration edges; assemble ends worktrees, reuses unchanged tags, stays general ([#13](https://github.com/git-rhizoid/rhizoid/pull/13)) **[BREAKING]** ([bc3928d])
- Rhizoid send-back makes a branch a series version for its upstream ([#15](https://github.com/git-rhizoid/rhizoid/pull/15)) ([d7158a9])
- Rhizoid bump keeps every pin in one place and bumps tool pins on branches ([#22](https://github.com/git-rhizoid/rhizoid/pull/22)) ([de65654])
- Rhizoid follow lays a slice exactly as idealkb's follow.sh does ([#25](https://github.com/git-rhizoid/rhizoid/pull/25)) ([2daaf9a])
- Bump now moves slice pins through follow, on a branch, gated ([#27](https://github.com/git-rhizoid/rhizoid/pull/27)) ([7356a99])
- Rhizcut takes and keeps cuttings, recorded in the graph ([#29](https://github.com/git-rhizoid/rhizoid/pull/29)) **[BREAKING]** ([788dbd4])


### Miscellaneous
- Release v0.1.0 ([#9](https://github.com/git-rhizoid/rhizoid/pull/9)) ([928f8e1])
- Release v0.1.1 ([#10](https://github.com/git-rhizoid/rhizoid/pull/10)) ([dbe7a85])
- Release v0.2.0 ([#14](https://github.com/git-rhizoid/rhizoid/pull/14)) ([eb0d679])
- Release v0.2.1 ([#16](https://github.com/git-rhizoid/rhizoid/pull/16)) ([3898cbe])
- Release v0.2.2 ([#18](https://github.com/git-rhizoid/rhizoid/pull/18)) ([a577486])
- Release v0.2.3 ([#21](https://github.com/git-rhizoid/rhizoid/pull/21)) ([bb2322b])
- Release v0.2.4 ([#24](https://github.com/git-rhizoid/rhizoid/pull/24)) ([514d7e7])
- Release v0.2.5 ([#26](https://github.com/git-rhizoid/rhizoid/pull/26)) ([606c795])
- Release v0.2.6 ([#28](https://github.com/git-rhizoid/rhizoid/pull/28)) ([9295128])



## [0.2.6]


### Bug Fixes
- Status asks origin and the named releases source, not only the clone's own refs ([#17](https://github.com/git-rhizoid/rhizoid/pull/17)) ([5384f37])
- Send-back drafts: numbered past versions sent, replaced safely on a re-run ([#19](https://github.com/git-rhizoid/rhizoid/pull/19)) ([d485f9b])
- A tool names what its gate may change, committed with the pin ([#23](https://github.com/git-rhizoid/rhizoid/pull/23)) ([f99d220])


### CI/CD
- Release as git tags and GitHub releases, not through crates.io ([#8](https://github.com/git-rhizoid/rhizoid/pull/8)) ([f00a451])


### Features
- Implement the boundary layer (manifest, CLI, ports) as a two-crate workspace ([#1](https://github.com/git-rhizoid/rhizoid/pull/1)) ([5f39def])
- Rhizoid status reads every edge of a repository graph, and agrees with graph-drift.sh ([#7](https://github.com/git-rhizoid/rhizoid/pull/7)) ([39845af])
- Rhizoid assemble merges a named list of branches onto its base and tags it ([#12](https://github.com/git-rhizoid/rhizoid/pull/12)) ([3e9efcb])
- Rhizoid status reads integration edges; assemble ends worktrees, reuses unchanged tags, stays general ([#13](https://github.com/git-rhizoid/rhizoid/pull/13)) **[BREAKING]** ([bc3928d])
- Rhizoid send-back makes a branch a series version for its upstream ([#15](https://github.com/git-rhizoid/rhizoid/pull/15)) ([d7158a9])
- Rhizoid bump keeps every pin in one place and bumps tool pins on branches ([#22](https://github.com/git-rhizoid/rhizoid/pull/22)) ([de65654])
- Rhizoid follow lays a slice exactly as idealkb's follow.sh does ([#25](https://github.com/git-rhizoid/rhizoid/pull/25)) ([2daaf9a])
- Bump now moves slice pins through follow, on a branch, gated ([#27](https://github.com/git-rhizoid/rhizoid/pull/27)) ([7356a99])


### Miscellaneous
- Release v0.1.0 ([#9](https://github.com/git-rhizoid/rhizoid/pull/9)) ([928f8e1])
- Release v0.1.1 ([#10](https://github.com/git-rhizoid/rhizoid/pull/10)) ([dbe7a85])
- Release v0.2.0 ([#14](https://github.com/git-rhizoid/rhizoid/pull/14)) ([eb0d679])
- Release v0.2.1 ([#16](https://github.com/git-rhizoid/rhizoid/pull/16)) ([3898cbe])
- Release v0.2.2 ([#18](https://github.com/git-rhizoid/rhizoid/pull/18)) ([a577486])
- Release v0.2.3 ([#21](https://github.com/git-rhizoid/rhizoid/pull/21)) ([bb2322b])
- Release v0.2.4 ([#24](https://github.com/git-rhizoid/rhizoid/pull/24)) ([514d7e7])
- Release v0.2.5 ([#26](https://github.com/git-rhizoid/rhizoid/pull/26)) ([606c795])



## [0.2.5]


### Bug Fixes
- Status asks origin and the named releases source, not only the clone's own refs ([#17](https://github.com/git-rhizoid/rhizoid/pull/17)) ([5384f37])
- Send-back drafts: numbered past versions sent, replaced safely on a re-run ([#19](https://github.com/git-rhizoid/rhizoid/pull/19)) ([d485f9b])
- A tool names what its gate may change, committed with the pin ([#23](https://github.com/git-rhizoid/rhizoid/pull/23)) ([f99d220])


### CI/CD
- Release as git tags and GitHub releases, not through crates.io ([#8](https://github.com/git-rhizoid/rhizoid/pull/8)) ([f00a451])


### Features
- Implement the boundary layer (manifest, CLI, ports) as a two-crate workspace ([#1](https://github.com/git-rhizoid/rhizoid/pull/1)) ([5f39def])
- Rhizoid status reads every edge of a repository graph, and agrees with graph-drift.sh ([#7](https://github.com/git-rhizoid/rhizoid/pull/7)) ([39845af])
- Rhizoid assemble merges a named list of branches onto its base and tags it ([#12](https://github.com/git-rhizoid/rhizoid/pull/12)) ([3e9efcb])
- Rhizoid status reads integration edges; assemble ends worktrees, reuses unchanged tags, stays general ([#13](https://github.com/git-rhizoid/rhizoid/pull/13)) **[BREAKING]** ([bc3928d])
- Rhizoid send-back makes a branch a series version for its upstream ([#15](https://github.com/git-rhizoid/rhizoid/pull/15)) ([d7158a9])
- Rhizoid bump keeps every pin in one place and bumps tool pins on branches ([#22](https://github.com/git-rhizoid/rhizoid/pull/22)) ([de65654])
- Rhizoid follow lays a slice exactly as idealkb's follow.sh does ([#25](https://github.com/git-rhizoid/rhizoid/pull/25)) ([2daaf9a])


### Miscellaneous
- Release v0.1.0 ([#9](https://github.com/git-rhizoid/rhizoid/pull/9)) ([928f8e1])
- Release v0.1.1 ([#10](https://github.com/git-rhizoid/rhizoid/pull/10)) ([dbe7a85])
- Release v0.2.0 ([#14](https://github.com/git-rhizoid/rhizoid/pull/14)) ([eb0d679])
- Release v0.2.1 ([#16](https://github.com/git-rhizoid/rhizoid/pull/16)) ([3898cbe])
- Release v0.2.2 ([#18](https://github.com/git-rhizoid/rhizoid/pull/18)) ([a577486])
- Release v0.2.3 ([#21](https://github.com/git-rhizoid/rhizoid/pull/21)) ([bb2322b])
- Release v0.2.4 ([#24](https://github.com/git-rhizoid/rhizoid/pull/24)) ([514d7e7])



## [0.2.4]


### Bug Fixes
- Status asks origin and the named releases source, not only the clone's own refs ([#17](https://github.com/git-rhizoid/rhizoid/pull/17)) ([5384f37])
- Send-back drafts: numbered past versions sent, replaced safely on a re-run ([#19](https://github.com/git-rhizoid/rhizoid/pull/19)) ([d485f9b])
- A tool names what its gate may change, committed with the pin ([#23](https://github.com/git-rhizoid/rhizoid/pull/23)) ([f99d220])


### CI/CD
- Release as git tags and GitHub releases, not through crates.io ([#8](https://github.com/git-rhizoid/rhizoid/pull/8)) ([f00a451])


### Features
- Implement the boundary layer (manifest, CLI, ports) as a two-crate workspace ([#1](https://github.com/git-rhizoid/rhizoid/pull/1)) ([5f39def])
- Rhizoid status reads every edge of a repository graph, and agrees with graph-drift.sh ([#7](https://github.com/git-rhizoid/rhizoid/pull/7)) ([39845af])
- Rhizoid assemble merges a named list of branches onto its base and tags it ([#12](https://github.com/git-rhizoid/rhizoid/pull/12)) ([3e9efcb])
- Rhizoid status reads integration edges; assemble ends worktrees, reuses unchanged tags, stays general ([#13](https://github.com/git-rhizoid/rhizoid/pull/13)) **[BREAKING]** ([bc3928d])
- Rhizoid send-back makes a branch a series version for its upstream ([#15](https://github.com/git-rhizoid/rhizoid/pull/15)) ([d7158a9])
- Rhizoid bump keeps every pin in one place and bumps tool pins on branches ([#22](https://github.com/git-rhizoid/rhizoid/pull/22)) ([de65654])


### Miscellaneous
- Release v0.1.0 ([#9](https://github.com/git-rhizoid/rhizoid/pull/9)) ([928f8e1])
- Release v0.1.1 ([#10](https://github.com/git-rhizoid/rhizoid/pull/10)) ([dbe7a85])
- Release v0.2.0 ([#14](https://github.com/git-rhizoid/rhizoid/pull/14)) ([eb0d679])
- Release v0.2.1 ([#16](https://github.com/git-rhizoid/rhizoid/pull/16)) ([3898cbe])
- Release v0.2.2 ([#18](https://github.com/git-rhizoid/rhizoid/pull/18)) ([a577486])
- Release v0.2.3 ([#21](https://github.com/git-rhizoid/rhizoid/pull/21)) ([bb2322b])



## [0.2.3]


### Bug Fixes
- Status asks origin and the named releases source, not only the clone's own refs ([#17](https://github.com/git-rhizoid/rhizoid/pull/17)) ([5384f37])
- Send-back drafts: numbered past versions sent, replaced safely on a re-run ([#19](https://github.com/git-rhizoid/rhizoid/pull/19)) ([d485f9b])


### CI/CD
- Release as git tags and GitHub releases, not through crates.io ([#8](https://github.com/git-rhizoid/rhizoid/pull/8)) ([f00a451])


### Features
- Implement the boundary layer (manifest, CLI, ports) as a two-crate workspace ([#1](https://github.com/git-rhizoid/rhizoid/pull/1)) ([5f39def])
- Rhizoid status reads every edge of a repository graph, and agrees with graph-drift.sh ([#7](https://github.com/git-rhizoid/rhizoid/pull/7)) ([39845af])
- Rhizoid assemble merges a named list of branches onto its base and tags it ([#12](https://github.com/git-rhizoid/rhizoid/pull/12)) ([3e9efcb])
- Rhizoid status reads integration edges; assemble ends worktrees, reuses unchanged tags, stays general ([#13](https://github.com/git-rhizoid/rhizoid/pull/13)) **[BREAKING]** ([bc3928d])
- Rhizoid send-back makes a branch a series version for its upstream ([#15](https://github.com/git-rhizoid/rhizoid/pull/15)) ([d7158a9])


### Miscellaneous
- Release v0.1.0 ([#9](https://github.com/git-rhizoid/rhizoid/pull/9)) ([928f8e1])
- Release v0.1.1 ([#10](https://github.com/git-rhizoid/rhizoid/pull/10)) ([dbe7a85])
- Release v0.2.0 ([#14](https://github.com/git-rhizoid/rhizoid/pull/14)) ([eb0d679])
- Release v0.2.1 ([#16](https://github.com/git-rhizoid/rhizoid/pull/16)) ([3898cbe])
- Release v0.2.2 ([#18](https://github.com/git-rhizoid/rhizoid/pull/18)) ([a577486])



## [0.2.2]


### Bug Fixes
- Status asks origin and the named releases source, not only the clone's own refs ([#17](https://github.com/git-rhizoid/rhizoid/pull/17)) ([5384f37])
- Send-back drafts: numbered past versions sent, replaced safely on a re-run ([#19](https://github.com/git-rhizoid/rhizoid/pull/19)) ([d485f9b])


### CI/CD
- Release as git tags and GitHub releases, not through crates.io ([#8](https://github.com/git-rhizoid/rhizoid/pull/8)) ([f00a451])


### Features
- Implement the boundary layer (manifest, CLI, ports) as a two-crate workspace ([#1](https://github.com/git-rhizoid/rhizoid/pull/1)) ([5f39def])
- Rhizoid status reads every edge of a repository graph, and agrees with graph-drift.sh ([#7](https://github.com/git-rhizoid/rhizoid/pull/7)) ([39845af])
- Rhizoid assemble merges a named list of branches onto its base and tags it ([#12](https://github.com/git-rhizoid/rhizoid/pull/12)) ([3e9efcb])
- Rhizoid status reads integration edges; assemble ends worktrees, reuses unchanged tags, stays general ([#13](https://github.com/git-rhizoid/rhizoid/pull/13)) **[BREAKING]** ([bc3928d])
- Rhizoid send-back makes a branch a series version for its upstream ([#15](https://github.com/git-rhizoid/rhizoid/pull/15)) ([d7158a9])


### Miscellaneous
- Release v0.1.0 ([#9](https://github.com/git-rhizoid/rhizoid/pull/9)) ([928f8e1])
- Release v0.1.1 ([#10](https://github.com/git-rhizoid/rhizoid/pull/10)) ([dbe7a85])
- Release v0.2.0 ([#14](https://github.com/git-rhizoid/rhizoid/pull/14)) ([eb0d679])
- Release v0.2.1 ([#16](https://github.com/git-rhizoid/rhizoid/pull/16)) ([3898cbe])



## [0.2.1]


### CI/CD
- Release as git tags and GitHub releases, not through crates.io ([#8](https://github.com/git-rhizoid/rhizoid/pull/8)) ([f00a451])


### Features
- Implement the boundary layer (manifest, CLI, ports) as a two-crate workspace ([#1](https://github.com/git-rhizoid/rhizoid/pull/1)) ([5f39def])
- Rhizoid status reads every edge of a repository graph, and agrees with graph-drift.sh ([#7](https://github.com/git-rhizoid/rhizoid/pull/7)) ([39845af])
- Rhizoid assemble merges a named list of branches onto its base and tags it ([#12](https://github.com/git-rhizoid/rhizoid/pull/12)) ([3e9efcb])
- Rhizoid status reads integration edges; assemble ends worktrees, reuses unchanged tags, stays general ([#13](https://github.com/git-rhizoid/rhizoid/pull/13)) **[BREAKING]** ([bc3928d])
- Rhizoid send-back makes a branch a series version for its upstream ([#15](https://github.com/git-rhizoid/rhizoid/pull/15)) ([d7158a9])


### Miscellaneous
- Release v0.1.0 ([#9](https://github.com/git-rhizoid/rhizoid/pull/9)) ([928f8e1])
- Release v0.1.1 ([#10](https://github.com/git-rhizoid/rhizoid/pull/10)) ([dbe7a85])
- Release v0.2.0 ([#14](https://github.com/git-rhizoid/rhizoid/pull/14)) ([eb0d679])



## [0.2.0]


### CI/CD
- Release as git tags and GitHub releases, not through crates.io ([#8](https://github.com/git-rhizoid/rhizoid/pull/8)) ([f00a451])


### Features
- Implement the boundary layer (manifest, CLI, ports) as a two-crate workspace ([#1](https://github.com/git-rhizoid/rhizoid/pull/1)) ([5f39def])
- Rhizoid status reads every edge of a repository graph, and agrees with graph-drift.sh ([#7](https://github.com/git-rhizoid/rhizoid/pull/7)) ([39845af])
- Rhizoid assemble merges a named list of branches onto its base and tags it ([#12](https://github.com/git-rhizoid/rhizoid/pull/12)) ([3e9efcb])
- Rhizoid status reads integration edges; assemble ends worktrees, reuses unchanged tags, stays general ([#13](https://github.com/git-rhizoid/rhizoid/pull/13)) **[BREAKING]** ([bc3928d])


### Miscellaneous
- Release v0.1.0 ([#9](https://github.com/git-rhizoid/rhizoid/pull/9)) ([928f8e1])
- Release v0.1.1 ([#10](https://github.com/git-rhizoid/rhizoid/pull/10)) ([dbe7a85])



## [0.1.1]


### CI/CD
- Release as git tags and GitHub releases, not through crates.io ([#8](https://github.com/git-rhizoid/rhizoid/pull/8)) ([f00a451])


### Features
- Implement the boundary layer (manifest, CLI, ports) as a two-crate workspace ([#1](https://github.com/git-rhizoid/rhizoid/pull/1)) ([5f39def])
- Rhizoid status reads every edge of a repository graph, and agrees with graph-drift.sh ([#7](https://github.com/git-rhizoid/rhizoid/pull/7)) ([39845af])
- Rhizoid assemble merges a named list of branches onto its base and tags it ([#12](https://github.com/git-rhizoid/rhizoid/pull/12)) ([3e9efcb])


### Miscellaneous
- Release v0.1.0 ([#9](https://github.com/git-rhizoid/rhizoid/pull/9)) ([928f8e1])



## [0.1.0]


### CI/CD
- Release as git tags and GitHub releases, not through crates.io ([#8](https://github.com/git-rhizoid/rhizoid/pull/8)) ([f00a451])


### Features
- Implement the boundary layer (manifest, CLI, ports) as a two-crate workspace ([#1](https://github.com/git-rhizoid/rhizoid/pull/1)) ([5f39def])
- Rhizoid status reads every edge of a repository graph, and agrees with graph-drift.sh ([#7](https://github.com/git-rhizoid/rhizoid/pull/7)) ([39845af])


