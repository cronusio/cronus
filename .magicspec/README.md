# About this folder <!-- magicspec-readme -->

This folder holds the records of the project's specification-driven development, kept by MagicSpec, an engine that has an AI coding agent specify, plan, break down and build the work before it writes code, and keeps the specifications, the plan and the code in step.

The records say what the product is meant to do and why, the plan it is built by, the tasks it was broken into and where the work stands, so a person or an agent picking the project up can continue it. The product's build, tests and packaging do not use them. They are changed through the engine's commands rather than by hand.

The engine is published at <https://github.com/cronusio/magicspec>.

To begin, download the archive of the [latest release](https://github.com/cronusio/magicspec/releases/latest), place its `skills/magicspec/` folder in your agent's skills folder and run `node <skills folder>/magicspec/scripts/executor.js init --host=<host>` from the project root, which sets the project up and keeps these records as they are; the [engine's readme](https://github.com/cronusio/magicspec) gives each host's folder, the runtime it needs and the other ways to install. Then type `/magicspec status` to see where the work stands and `/magicspec help` for the other commands (`$magicspec` in Codex).

The engine rewrites this file when its text differs from the one it ships. To keep a text of your own here, replace the file and leave out the comment after the heading: the engine then leaves the file as it is.
