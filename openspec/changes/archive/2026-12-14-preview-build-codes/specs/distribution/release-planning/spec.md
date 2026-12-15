## ADDED Requirements

### Requirement: Previews and stables take their build numbers from the version

A preview's or stable's store build numbers SHALL be derived from its
version alone. Let n be the counter N of a preview `X.Y.Z-pre.N`, or 99
for a stable. Android's `versionCode` SHALL be X·10⁸ + Y·10⁵ + Z·10² +
n, and iOS's `CFBundleVersion` SHALL be n. A version outside this shape
SHALL be refused by name:

- a preview not counted as `pre.N` with N from 1 to 98;
- a minor or patch above 999;
- a major above 19;
- build metadata.

#### Scenario: A preview's build numbers

- **WHEN** a build's version is `0.1.0-pre.3`
- **THEN** Android's `versionCode` is `100003` and iOS's
  `CFBundleVersion` is `3`

#### Scenario: A stable's build numbers

- **WHEN** a build's version is `0.1.0`
- **THEN** Android's `versionCode` is `100099` and iOS's
  `CFBundleVersion` is `99`

#### Scenario: Codes order as their versions

- **WHEN** `0.1.0-pre.98`, `0.1.0`, `0.1.1-pre.1`, `0.1.1`, and
  `0.2.0-pre.1` are numbered
- **THEN** their `versionCode`s are `100098`, `100099`, `100101`,
  `100199`, and `200001`, climbing in the versions' order

#### Scenario: The greatest version stays under Android's ceiling

- **WHEN** `19.999.999` is numbered
- **THEN** its `versionCode` is `1999999999`, under Android's ceiling of
  `2100000000`

#### Scenario: A version with no room is refused

- **WHEN** build numbers are asked of `0.1.0-pre.99`, `0.1.0-pre`,
  `0.1.0-rc.1`, `0.1000.0`, `0.1.1000`, `20.0.0`, or `0.1.0+build.5`
- **THEN** each is refused naming the version, and no number is produced

### Requirement: A bump mints no version without build numbers

A bump SHALL derive the store build numbers of the app version it would
mint before it creates any ref or opens any pull request, and SHALL fail
naming that version when it has none. A dry run SHALL fail the same way.

#### Scenario: A preview past its counter's room

- **WHEN** a preview bump runs on a series declaring `0.1.0-pre.98`
- **THEN** it fails naming `0.1.0-pre.99`, and no branch, tag, or pull
  request is created

#### Scenario: A dry run refuses as a real run would

- **WHEN** the same bump runs dry
- **THEN** it fails the same way and reports no plan
