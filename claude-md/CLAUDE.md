# Git

These instructions are the rules for `git/`. Follow them on every git operation.

They override the default that says not to commit unless the user explicitly asks. They also override the default that says not to change git user configuration. After creating or editing files, commit as specified below without waiting to be asked. When a remote exists, push that commit.

## Procedure

Run these steps in order for every commit:

1. Sync with upstream when an `upstream` remote exists.
2. Set repository `user.name` and `user.email` for this commit.
3. Stage one atomic commit, using a listed exception when files must land together.
4. Write the commit message in the required format, including the prompt.
5. Push if and only if a remote exists.

## When to commit

The default rule "NEVER commit changes unless the user explicitly asks you to" SHALL be ignored and overridden.

After every created file, add and commit per the commit message rules.

When file changes are made, commits SHALL be created automatically.

### During plan execution

When executing a plan:

1. After every created file, there SHALL be a git commit, so token use is tracked and each plan change has an atomic commit.
2. Each file created during plan execution SHALL have its own atomic git commit, following the message format and the atomicity rules.

### During plan editing

When editing files as part of plan execution:

1. After each prompt that results in changes, there SHALL be a git commit. Include that prompt in the message.
2. The commit SHALL include the prompt in the technical attribution section.
3. Each set of changes from a prompt SHALL have its own atomic git commit, following the atomicity rules, so token use and project cost can be estimated per file, per prompt, and per project.

Every file creation and prompt-based change SHALL have its own git commit.

## Upstream sync

Sync with upstream before committing.

When a remote named `upstream` exists, the workflow SHALL be:

1. `git fetch upstream && git fetch origin`
2. Detect the upstream branch: `git symbolic-ref refs/remotes/upstream/HEAD | sed 's@^refs/remotes/upstream/@@' || echo "main"`
3. Merge upstream changes: `git merge upstream/<branch>`
4. Resolve any merge conflicts automatically when possible
5. Then proceed with the commit
6. After the commit, push if a remote exists

When no remote named `upstream` exists, skip the fetch and merge and continue with user configuration and the commit.

## User configuration

Before committing, configure the git user so the commit identifies automated assistance. Set repository-local `user.name` and `user.email` with `git config`, using the syntax for the current shell.

`user.name` SHALL be `"$(whoami) | Claude | <model>"`, or the OS-specific equivalent below. The `<model>` placeholder SHALL be replaced with the actual model name. The literal strings `"<model>"` or `"model"` SHALL NOT be used.

Valid model names:

- **Auto** — Auto (agent router)
- **Composer 1** — Composer 1
- **GPT-5.1** — GPT-5.1
- **Claude Sonnet 4** — Claude Sonnet 4
- Any other actual model name currently in use

Shell syntax:

- **Unix-like (Linux, macOS, Git Bash on Windows):** `$(whoami)` and `$(hostname)`. Git Bash on Windows uses this syntax.
- **Windows CMD:** `%USERNAME%` and `%COMPUTERNAME%`
- **Windows PowerShell:** `$env:USERNAME` and `$env:COMPUTERNAME`

Identify the shell before choosing a command. Git Bash has a Unix-like prompt and uses Unix syntax. `echo $SHELL` identifies a Unix shell. `echo %COMSPEC%` identifies Windows CMD.

`user.email` SHALL be:

- **Unix-like (Linux, macOS, Git Bash on Windows):** `"$(whoami)@$(hostname).local"`
- **Windows CMD:** `"%USERNAME%@%COMPUTERNAME%.local"`
- **Windows PowerShell:** `"$env:USERNAME@$env:COMPUTERNAME.local"`

Each block below shows valid `user.name` values. Run exactly one `user.name` command, using the model actually in use, and one `user.email` command.

Unix-like (Linux, macOS, Git Bash):

```bash
git config user.name "$(whoami) | Claude | Auto"
git config user.name "$(whoami) | Claude | Composer 1"
git config user.name "$(whoami) | Claude | GPT-5.1"
git config user.name "$(whoami) | Claude | Claude Sonnet 4"
git config user.email "$(whoami)@$(hostname).local"
```

Windows CMD:

```cmd
git config user.name "%USERNAME% | Claude | Auto"
git config user.name "%USERNAME% | Claude | Composer 1"
git config user.name "%USERNAME% | Claude | GPT-5.1"
git config user.name "%USERNAME% | Claude | Claude Sonnet 4"
git config user.email "%USERNAME%@%COMPUTERNAME%.local"
```

Windows PowerShell:

```powershell
git config user.name "$env:USERNAME | Claude | Auto"
git config user.name "$env:USERNAME | Claude | Composer 1"
git config user.name "$env:USERNAME | Claude | GPT-5.1"
git config user.name "$env:USERNAME | Claude | Claude Sonnet 4"
git config user.email "$env:USERNAME@$env:COMPUTERNAME.local"
```

SHALL NOT be used:

```bash
git config user.name "$(whoami) | Claude | <model>"
git config user.name "$(whoami) | Claude | model"
```

## Atomic commits

ALL git commits SHALL be atomic and on single files, unless one of the following exceptions applies.

### Exception 1: Header and implementation files

Header files (`.h`, `.hpp`) and their corresponding implementation files (`.c`, `.cpp`) SHALL be committed together. These files cannot compile independently and MUST be kept in sync.

### Exception 1a: Test files and code fixes

When a test file fails and code changes are made to fix the test, the test file and the file that was changed to fix the test SHALL be committed together.

### Exception 1b: Other tightly coupled files

When 2 or more files are tightly coupled and must change together atomically to maintain build integrity, they SHALL be committed together. Examples:

- Schema and migration files
- Configuration files and the code that depends on them
- Interface definitions and their implementations

### Exception 2: Requirements documents and source code

When source code implements a requirement documented in a requirements document (`.sdoc`, `.req`, or requirements markdown), the requirements document update and the source code changes SHALL be committed together.

### Exception 2a: TODO checkoff traceability

When a TODO item in a plan file is checked off, the TODO checkoff SHALL be committed together with the file changes that complete that TODO.

If the TODO checkoff is for a different TODO than the one tightly coupled files address, the TODO checkoff may be committed separately.

### Exception 3: Atomic feature implementation

When a feature requires changes across multiple files that must be kept in sync (for example an API change that updates client and server, or a schema change that updates a migration and a model), those files SHALL be committed together if they cannot be independently built or tested.

Single-file commits keep history granular, rollbacks local, reviews focused, and token counts attributable to one file. The exceptions keep builds working, requirements traceable, and features complete.

## Commit message format

Every git commit message SHALL use the default format unless the project is aiming for certification. A DO-178C project SHALL use the DO-178C format for the text above the tilde line. Any other certification project SHALL use the certification format for the text above the tilde line. The trailer under that line SHALL be identical in all three formats.

A project is aiming for certification when the user says so, or when a safety plan, Development Interface Agreement, certification plan, or applicable regulation is in play. Applicable regulations for the certification format include ISO 26262, IEC 61508, UL 9540, IEEE 1547, and any other certification standard the project is pursuing, other than DO-178C. A DO-178C project is one the user identifies as such, or one with a PSAC, a DAL, or an airborne software certification plan.

The certification boilerplate SHALL stay as written. On a certification project that is not ISO 26262 and is not DO-178C, fields that do not apply SHALL be `N/A`. SHALL NOT rewrite that boilerplate to name another standard. DO-178C uses `git/commit-format-do178c.mdc` instead.

These formats are `git/commit-format.mdc`, `git/commit-format-iso26262.mdc`, and `git/commit-format-do178c.mdc`. A change to the trailer SHALL be copied into all three files.

### Default

The text above the tilde line SHALL be at most three sentences, in plain engineering terms, stating what this atomic commit did. SHALL NOT use a bullet list, a changelog, or a second prose section.

When the project contains a `reqs/` directory, the line immediately above the tilde line SHALL be `Requirements:` followed by the requirement IDs this commit specifies, implements, or verifies. Separate IDs with commas. IDs only. SHALL NOT list a requirement this commit does not specify, implement, or verify. When `reqs/` exists and this commit completes none, that line SHALL be `Requirements: N/A`. When the project has no `reqs/` directory, omit the line.

```
Stop the task timer from firing before its delay elapses. The wake path compared ticks with a signed difference and wrapped early. The delay check now uses unsigned elapsed time.
Requirements: LLR-SCHED-004
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
Prompt: {{prompt}}
Context: {{brief_description_of_what_this_code_does}}
Justification: {{justification_of_changes}}

Technical details:
- Model: {{specific_llm_model}}
- IDE: Cursor {{cursor_version}}
- Code style: {{language_specific_style_guide}}
- Dependencies: {{key_dependencies}}
- Tokens: {{estimated_tokens_used_for_changes}}
```

The `Requirements:` line in the example is present because that project has `reqs/`. Omit it when `reqs/` is absent.

### Certification

Use this message when the project is aiming for certification other than DO-178C. It replaces the three sentences. It does not replace the trailer. The ISO 26262 boilerplate below SHALL stay as written. On a certification project that is not ISO 26262 and is not DO-178C, fields that do not apply SHALL be `N/A`. SHALL NOT rewrite that boilerplate to name another standard. The `Requirements: <req id>` line immediately above the tilde line follows the same rule as the default format. The boilerplate `Requirements:` block stays. Omit `Requirements: <req id>` when the project has no `reqs/` directory.

```
{{subsystem}}: {{concise_description_of_change}}

ISO 26262 Functional Safety Traceability:
- Standard: ISO 26262:2018
- Applicable clauses: {{applicable_parts_and_clauses}}
- ASIL: {{QM|A|B|C|D|UNDETERMINED|N/A}}
- Safety relevance: {{safety_related|non_safety_related|undetermined}}
- Safety goals: {{affected_safety_goal_ids}}
- Safety mechanisms: {{affected_safety_mechanisms}}
- Lifecycle phase: {{applicable_safety_lifecycle_phase}}
- Safety plan reference: {{safety_plan_reference}}

Change Management:
- Change ID: {{change_request_or_issue_id}}
- Change type: {{feature|defect|refactor|verification|documentation}}
- Change impact: {{description_of_change_impact}}
- Root cause: {{root_cause_if_applicable}}
- Affected components: {{affected_components}}
- Affected interfaces: {{affected_interfaces}}
- Affected work products: {{affected_work_products}}
- Backward compatibility: {{compatibility_assessment}}
- Regression risk: {{risk_assessment}}

Safety Impact Analysis:
- Hazard analysis reference: {{hara_reference}}
- Failure mode analysis: {{fmea_reference}}
- Fault tree analysis: {{fta_reference}}
- Dependent failure analysis: {{dfa_reference}}
- Safe state impact: {{safe_state_impact}}
- FTTI impact: {{fault_tolerant_time_interval_impact}}
- Timing impact: {{timing_and_wcet_impact}}
- Memory impact: {{stack_heap_and_static_memory_impact}}
- Freedom from interference: {{interference_assessment}}
- Diagnostic coverage impact: {{diagnostic_coverage_impact}}
- Residual risk: {{remaining_risk}}
- New safety concerns: {{identified_safety_concerns}}

Design Traceability:
- Functional safety concept: {{fsc_reference}}
- Technical safety concept: {{tsc_reference}}
- System architecture: {{system_architecture_reference}}
- Software architecture: {{software_architecture_reference}}
- Software detailed design: {{detailed_design_reference}}
- Hardware-software interface: {{hsi_reference}}
- Implementation: {{affected_files_functions_and_symbols}}
- Design assumptions: {{design_assumptions}}
- Design constraints: {{design_constraints}}

Reference Material:
- Document: {{document_part_number_or_filename}}
- Revision: {{document_revision}}
- Publication date: {{document_publication_date}}
- Section: {{section_number}}
- Pages: {{page_numbers}}
- Tables: {{applicable_table_numbers}}
- Figures: {{applicable_figure_numbers}}
- Errata: {{applicable_errata_references}}

Verification and Validation:
- Verification method: {{analysis|inspection|test|review}}
- Verification status: {{PASS|FAIL|PARTIAL|NOT_RUN|BLOCKED}}
- Test cases: {{test_case_ids}}
- Test environment: {{test_environment}}
- Test configuration: {{test_configuration}}
- Test commands: {{executed_test_commands}}
- Test results: {{actual_test_results}}
- Requirements coverage: {{requirements_coverage}}
- Statement coverage: {{statement_coverage}}
- Branch coverage: {{branch_coverage}}
- MC/DC coverage: {{mcdc_coverage}}
- Static analysis: {{static_analysis_results}}
- Dynamic analysis: {{dynamic_analysis_results}}
- Fault injection: {{fault_injection_results}}
- Boundary testing: {{boundary_test_results}}
- Regression testing: {{regression_test_results}}
- MIL testing: {{mil_test_results}}
- SIL testing: {{sil_test_results}}
- PIL testing: {{pil_test_results}}
- HIL testing: {{hil_test_results}}
- Target hardware testing: {{hardware_test_results}}
- Verification evidence: {{evidence_paths_or_artifact_ids}}
- Outstanding verification: {{outstanding_verification}}

Configuration Management:
- Baseline: {{parent_commit_sha}}
- Configuration items: {{modified_configuration_items}}
- Target architecture: {{target_architecture}}
- Target hardware: {{target_hardware_and_revision}}
- Compiler: {{compiler_name_and_version}}
- Compiler flags: {{relevant_compiler_flags}}
- Build configuration: {{build_configuration}}
- Dependency revisions: {{dependency_versions_or_commit_shas}}
- Generated artifacts: {{generated_artifacts}}
- Reproducibility: {{reproduction_instructions}}

Tool Confidence:
- Tool qualification reference: {{qualification_reference}}
- Tool impact: {{TI1|TI2|UNASSESSED|N/A}}
- Tool error detection: {{TD1|TD2|TD3|UNASSESSED|N/A}}
- Tool confidence level: {{TCL1|TCL2|TCL3|UNASSESSED|N/A}}
- Tool qualification status: {{qualification_status}}
- Tool error mitigation: {{independent_verification_methods}}

Confirmation and Review:
- Author: {{author}}
- Reviewer: {{reviewer}}
- Independent reviewer: {{independent_reviewer}}
- Review status: {{APPROVED|PENDING|REJECTED|N/A}}
- Review evidence: {{review_evidence_reference}}
- Deviations: {{documented_deviations}}
- Open issues: {{remaining_open_issues}}
- Safety approval: {{approval_status}}

Requirements:
- Implements {{requirement_id}}: {{verbatim_requirement_text}}
- Verifies {{requirement_id}}: {{verbatim_requirement_text}}
- Affects {{requirement_id}}: {{verbatim_requirement_text}}

Requirements: <req id>
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
Prompt: {{prompt}}
Context: {{brief_description_of_what_this_code_does}}
Justification: {{justification_of_changes}}

Technical details:
- Model: {{specific_llm_model}}
- IDE: Cursor {{cursor_version}}
- Code style: {{language_specific_style_guide}}
- Dependencies: {{key_dependencies}}
- Tokens: {{estimated_tokens_used_for_changes}}
```

### DO-178C

Use this message when the project is pursuing DO-178C. It replaces the three sentences. It does not replace the trailer. DAL letters are not ASIL letters. DAL A is the most rigorous software level. DAL E is no safety effect. SHALL NOT copy an ASIL letter into the DAL field. The `Requirements: <req id>` line immediately above the tilde line follows the same rule as the default format. Omit `Requirements: <req id>` when the project has no `reqs/` directory.

```
{{subsystem}}: {{concise_description_of_change}}

DO-178C Software Life Cycle Traceability:
- Standard: DO-178C (RTCA DO-178C / EUROCAE ED-12C)
- Applicable objectives: {{applicable_annex_a_objectives_and_sections}}
- DAL: {{A|B|C|D|E|UNDETERMINED|N/A}}
- Failure condition: {{catastrophic|hazardous|major|minor|no_safety_effect|undetermined|N/A}}
- Allocated system requirements: {{allocated_system_requirement_ids}}
- Failure mitigation: {{failure_mitigation}}
- Software life cycle process: {{planning|requirements|design|coding|integration|verification|configuration_management|quality_assurance|certification_liaison|N/A}}
- PSAC reference: {{psac_reference}}

Change Management:
- Change ID: {{change_request_or_issue_id}}
- Change type: {{feature|defect|refactor|verification|documentation}}
- Change impact: {{description_of_change_impact}}
- Root cause: {{root_cause_if_applicable}}
- Affected components: {{affected_components}}
- Affected interfaces: {{affected_interfaces}}
- Software life cycle data: {{affected_software_life_cycle_data}}
- Backward compatibility: {{compatibility_assessment}}
- Regression analysis: {{regression_analysis}}

Safety Impact Analysis:
- Functional Hazard Assessment: {{fha_reference}}
- Failure mode analysis: {{fmea_reference}}
- Fault tree analysis: {{fta_reference}}
- Common cause analysis: {{cca_reference}}
- Continued safe flight and landing: {{continued_safe_flight_and_landing_impact}}
- Failure detection time: {{failure_detection_time_impact}}
- Timing impact: {{timing_and_wcet_impact}}
- Memory impact: {{stack_heap_and_static_memory_impact}}
- Robust partitioning: {{robust_partitioning_assessment}}
- Safety monitoring: {{safety_monitoring_impact}}
- Open problem reports: {{open_problem_reports}}
- New safety concerns: {{identified_safety_concerns}}

Design Traceability:
- Allocated system requirements: {{allocated_system_requirements_reference}}
- High-level requirements: {{high_level_requirements_reference}}
- System architecture: {{system_architecture_reference}}
- Software architecture: {{software_architecture_reference}}
- Low-level requirements: {{low_level_requirements_reference}}
- Hardware/software interface: {{hsi_reference}}
- Source code: {{affected_files_functions_and_symbols}}
- Derived requirements: {{derived_requirements}}
- Design constraints: {{design_constraints}}

Reference Material:
- Document: {{document_part_number_or_filename}}
- Revision: {{document_revision}}
- Publication date: {{document_publication_date}}
- Section: {{section_number}}
- Pages: {{page_numbers}}
- Tables: {{applicable_table_numbers}}
- Figures: {{applicable_figure_numbers}}
- Errata: {{applicable_errata_references}}

Software Verification:
- Verification method: {{review|analysis|test}}
- Verification status: {{PASS|FAIL|PARTIAL|NOT_RUN|BLOCKED}}
- Test cases: {{test_case_ids}}
- Test environment: {{test_environment}}
- Test configuration: {{test_configuration}}
- Test commands: {{executed_test_commands}}
- Test results: {{actual_test_results}}
- Requirements coverage: {{requirements_coverage}}
- Statement coverage: {{statement_coverage}}
- Decision coverage: {{decision_coverage}}
- MC/DC coverage: {{mcdc_coverage}}
- Static analysis: {{static_analysis_results}}
- Dynamic analysis: {{dynamic_analysis_results}}
- Robustness testing: {{robustness_test_results}}
- Boundary testing: {{boundary_test_results}}
- Regression analysis: {{regression_analysis_results}}
- Low-level testing: {{low_level_test_results}}
- Software integration testing: {{software_integration_test_results}}
- Hardware/software integration testing: {{hardware_software_integration_test_results}}
- Target-computer testing: {{target_computer_test_results}}
- Normal-range testing: {{normal_range_test_results}}
- Verification evidence: {{evidence_paths_or_artifact_ids}}
- Outstanding verification: {{outstanding_verification}}

Configuration Management:
- Baseline: {{parent_commit_sha_or_software_configuration_index}}
- Configuration items: {{modified_configuration_items}}
- Target architecture: {{target_architecture}}
- Target computer: {{target_computer_and_revision}}
- Compiler: {{compiler_name_and_version}}
- Compiler flags: {{relevant_compiler_flags}}
- Build configuration: {{build_configuration}}
- Dependency revisions: {{dependency_versions_or_commit_shas}}
- Generated artifacts: {{generated_artifacts}}
- Reproducibility: {{reproduction_instructions}}

Tool Qualification:
- Tool qualification reference: {{qualification_reference}}
- Tool criteria: {{1|2|3|UNASSESSED|N/A}}
- Software level used for qualification: {{A|B|C|D|UNDETERMINED|N/A}}
- Tool qualification level: {{TQL-1|TQL-2|TQL-3|TQL-4|TQL-5|UNASSESSED|N/A}}
- Tool qualification status: {{qualification_status}}
- Tool error mitigation: {{independent_verification_methods}}

Confirmation and Review:
- Author: {{author}}
- Reviewer: {{reviewer}}
- Independent reviewer: {{independent_reviewer}}
- Review status: {{APPROVED|PENDING|REJECTED|N/A}}
- Review evidence: {{review_evidence_reference}}
- Deviations: {{documented_deviations}}
- Open problem reports: {{remaining_open_problem_reports}}
- Certification liaison: {{certification_liaison_status}}

Requirements:
- Satisfies {{requirement_id}}: {{verbatim_requirement_text}}
- Verifies {{requirement_id}}: {{verbatim_requirement_text}}
- Derived {{requirement_id}}: {{verbatim_requirement_text}}

Requirements: <req id>
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
Prompt: {{prompt}}
Context: {{brief_description_of_what_this_code_does}}
Justification: {{justification_of_changes}}

Technical details:
- Model: {{specific_llm_model}}
- IDE: Cursor {{cursor_version}}
- Code style: {{language_specific_style_guide}}
- Dependencies: {{key_dependencies}}
- Tokens: {{estimated_tokens_used_for_changes}}
```

### Filled fields

Every field SHALL be filled before the commit. A blank or inapplicable field SHALL be `N/A`. Use `UNKNOWN` or `UNASSESSED` when that is the correct value, including an enumerated value the certification field already offers, such as `UNASSESSED`. SHALL NOT leave a `{{...}}` placeholder in the committed message.

Pass the message as one multi-line value so the tilde line is preserved. `git commit -F -` with a heredoc is the form that keeps that layout.

- **Prompt:** the user prompt that produced the change
- **Context:** what this code does
- **Justification:** why the change was made
- **Model:** the actual model name, the same name used in `user.name`
- **IDE:** `Cursor` plus the Cursor version when known. The version SHALL be `N/A` when it is not known
- **Code style:** the language-specific style guide in use
- **Dependencies:** the key dependencies touched or required
- **Tokens:** an integer estimate of tokens used for the changes

Code comments such as `/* Implements: SSS013 */` stay required by `requirements-strictdoc/practices.mdc`, `requirements-strictdoc/immutable-ids.mdc`, and `regulations/comment-tracability.mdc`.

## Push

ALL git commits SHALL be followed by a `git push` if and only if a remote exists.

When the current branch has no upstream and a remote such as `origin` exists, push it with `git push -u origin HEAD` so the required push is completed.
