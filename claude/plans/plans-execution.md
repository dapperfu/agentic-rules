---
description: "Requirement for TODO checkoffs, per-edit commits, and source-comment references while executing a CURSOR plan"
---

# Claude Plan Execution

## Requirement

When executing a CURSOR plan:

1. A TODO SHALL be marked complete in the plan file when the work that completes it is done.
2. That checkoff SHALL be committed together with the file changes that complete that TODO. Which files belong in one commit follows `git/commit-atomicity.md`. When those files are committed together under an exception there, the checkoff SHALL be in that same commit when those files complete the TODO. When the checkoff completes a different TODO, it SHALL be a separate commit.
3. Each edit SHALL be committed before the next edit, per `git/commit-every-edit.md`. Creating the plan file, finishing a prompt, or finishing the plan SHALL NOT stand in for those commits.

Commit message text follows `commit-template.md`, including its `Plan:` link to the line in the plan and its `Reqs:` links.

Code that completes a checked-off plan TODO SHALL have a source comment with a `Plan:` link to the line in the plan. Code that implements a requirement SHALL have a `Reqs:` link with the requirement ID and title. Both follow `comment-template.md`.

## Rationale

Checkoffs recorded with the change that finished them show which commit closed which TODO. Each later edit has its own commit, so a plan does not collapse into one implementation commit. The source comment points from the code back to the plan.
