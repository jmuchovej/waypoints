## MODIFIED Requirements

### Requirement: A device frame is a sourced render

A device frame SHALL be a render of the device the capture was taken on,
never committed, and described by a record naming its image, screen
rect, corner radius and capture scale. The keyed frame and its sources
SHALL be held in the store's frames prefix, outside every channel's
prefix, laid out as the frames directory is with the keyed frames alone
at its top level. The capture SHALL be clipped to the screen rect and
the frame drawn over it, so the frame's own cutouts occlude the capture.

#### Scenario: Composing into a frame

- **WHEN** a capture is composed into its device's frame
- **THEN** the capture is clipped to the recorded screen rect and the
  frame is drawn over it, so the camera cutout covers the capture as the
  hardware does

#### Scenario: Adding a device

- **WHEN** a new device frame is wanted
- **THEN** it is a render exported under the license, keyed, placed in
  the frames directory, uploaded with its sources to the store's frames
  prefix by the person who exported it, and named by a record, and
  nothing new enters history

#### Scenario: A frame is absent

- **WHEN** a referenced frame image is not in the frames directory
- **THEN** the render fails naming it and where to obtain it — the
  store's frames prefix, through the command that fetches it — rather
  than with a bare file-not-found

#### Scenario: A frame is never served

- **WHEN** a request to the download surface names a key under the
  frames prefix
- **THEN** it is refused and no object is read, because the key names no
  channel and no version

## ADDED Requirements

### Requirement: A capture is held in the store once minted

A capture SHALL be held in the artifact store's captures prefix, outside
every channel's prefix, keyed by platform, locale and name as the
captures directory is. It SHALL be written there only by the person who
minted it, and SHALL NOT be committed.

#### Scenario: Publishing a capture

- **WHEN** a person mints a capture and uploads it
- **THEN** it sits under the captures prefix at the same platform,
  locale and name path the renderer reads, and the next release run's
  listing composes it

#### Scenario: A capture is re-minted

- **WHEN** a person replaces a capture in the store with a newer one
- **THEN** later release runs compose the newer capture, and a listing
  already shipped with an earlier release keeps the capture it was
  rendered with

#### Scenario: A capture the store lacks

- **WHEN** a screen references a capture the captures prefix does not
  hold
- **THEN** a release run's render fails and names the missing capture

### Requirement: A release run fetches the listing's inputs before rendering

Before it renders the listing, a release run SHALL fetch the keyed
frames and every capture the store holds into the frames and captures
directories, and nothing a frame was made from. No frame or capture
SHALL enter history, a run artifact, or a channel's prefix, except
composed into a rendered screenshot.

#### Scenario: Rendering on a runner that holds no input

- **WHEN** a release run reaches its render on a runner whose tree holds
  no frame and no capture
- **THEN** it has first fetched them from the store, and the render
  finds every frame and capture the listing references

#### Scenario: The sources stay in the store

- **WHEN** a release run fetches the listing's inputs
- **THEN** it reads the keyed frames at the top of the frames prefix and
  the captures, and none of the exports or the screen fill the frames
  were made from

#### Scenario: An empty frames prefix stops the run

- **WHEN** the frames prefix holds no keyed frame
- **THEN** the fetch fails naming the prefix and the command that
  uploads to it, and nothing is rendered

#### Scenario: Inputs leave the runner only composed

- **WHEN** a dry run uploads its artifacts, or a real run uploads its
  release
- **THEN** no frame or capture image is among the uploaded files, and
  each appears only inside a rendered screenshot
