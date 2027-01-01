# ADR: Start every label with "saligan"

Type: project
Status: accepted
Classification: data

## Problem

Before we hash or sign something, we put a short label in front of it that says what it is and which version of the format it uses. The label keeps a fingerprint made for one purpose from being passed off as another. It can't be changed for entries that are already made, so we have to choose its wording before the first one.

## Decision

Every label that we define starts with the word "saligan", such as `saligan/entry/v1`.

This doesn't cover checkpoints, where we follow the labels of the public formats. The list of labels and their exact bytes are proposed details in the [design](../../../specs/design/01-entries.md).

## Alternatives considered

- **A neutral label without the project's name.** It would still fit if the project were renamed. But another project could choose the same label by accident.

## Consequences

What has to be true once this is built:

- The code keeps all our labels in one list. A test checks that each starts with "saligan", and that no two are the same.
- Fixed examples of fingerprints include the label, so that a change to it fails a test.

There is no TLA+ model for this, because a model wouldn't cover exact bytes.

What it costs, and what could go wrong:

- **If the project is ever renamed, the old name stays in old entries.** They can still be checked.
