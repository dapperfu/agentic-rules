---
description: "ISO 26262 git commit message. Three sentences, ISO 26262 traceability verbiage, a 20-tilde line above Technical details, and no Co-authored-by trailer."
---

# Git Commit Message Format

## Requirement

Every git commit message SHALL use this ISO 26262 format.

The text above the first tilde line SHALL be at most three sentences, in plain engineering terms, stating what this atomic commit did. SHALL NOT use a bullet list, a changelog, or a second prose section.

When the project contains a `reqs/` directory, the line immediately above the first tilde line SHALL be `Requirements:` followed by the requirement IDs this commit specifies, implements, or verifies. Separate IDs with commas. IDs only. SHALL NOT list a requirement this commit does not specify, implement, or verify. System-level project requirements SHALL use MIL-STD-498 identifiers such as `SRS001`. A modeling item or system goal MAY use `<NOUN>-<ID>` such as `GOAL-001`. See `strictdoc/requirement-ids.md`. When `reqs/` exists and this commit completes none, that line SHALL be `Requirements: N/A`. When the project has no `reqs/` directory, omit the line.

The ISO 26262 verbiage below the Prompt, Context, and Justification lines SHALL stay as written. A field that does not apply SHALL be `N/A`, or the enumerated value that field already offers, such as `UNASSESSED`.

A line of exactly 20 tilde characters SHALL appear immediately above `Technical details:`.

The commit message SHALL NEVER contain a `Co-authored-by:` trailer. SHALL NOT add that trailer, and SHALL remove it if a tool inserts it.

```
Stop the task timer from firing before its delay elapses. The wake path compared ticks with a signed difference and wrapped early. The delay check now uses unsigned elapsed time.
Requirements: SRS001
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
Prompt: {{verbatim prompt}}
Context: {{brief_description_of_what_this_code_does}}
Justification: {{justification_of_changes}}

ISO 26262 Functional Safety Traceability:
- Standard: ISO 26262:2018
- Applicable clauses: {{applicable_parts_and_clauses}}
- ASIL: {{QM|A|B|C|D|UNDETERMINED|N/A}}
- Safety relevance: {{safety_related|non_safety_related|undetermined}}
- Safety goals: {{affected_safety_goal_ids}}
- Safety requirements: {{safety_requirement_ids}}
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
- Impact analysis: {{impact_on_safety_requirements_and_work_products}}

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
- Work product: {{iso26262_work_product_and_part_clause}}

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
- Verification: {{test_or_review_ids_that_verify_this_change}}
- Test cases: {{test_case_ids}}
- Test environment: {{test_environment}}
- Test configuration: {{test_configuration}}
- Test commands: {{executed_test_commands}}
- Test results: {{actual_test_results}}
- Requirements coverage: {{requirements_coverage}}
- Outstanding verification: {{outstanding_verification}}

Configuration Management:
- Baseline: {{parent_commit_sha}}
- Configuration items: {{modified_configuration_items}}
- Target architecture: {{target_architecture}}
- Target hardware: {{target_hardware_and_revision}}

Tool Confidence:
- Tool qualification reference: {{qualification_reference}}
- Tool impact: {{TI1|TI2|UNASSESSED|N/A}}
- Tool error detection: {{TD1|TD2|TD3|UNASSESSED|N/A}}
- Tool confidence level: {{TCL1|TCL2|TCL3|UNASSESSED|N/A}}

Confirmation and Review:
- Author: {{author}}
- Reviewer: {{reviewer}}
- Independent reviewer: {{independent_reviewer}}
- Review status: {{APPROVED|PENDING|REJECTED|N/A}}

Requirements:
- Implements {{requirement_id}}: {{verbatim_requirement_text}}
- Verifies {{requirement_id}}: {{verbatim_requirement_text}}
- Affects {{requirement_id}}: {{verbatim_requirement_text}}

~~~~~~~~~~~~~~~~~~~~
Technical details:
- Model: {{specific_llm_model}}
- IDE: Claude {{claude_version}}
- Code style: {{language_specific_style_guide}}
- Dependencies: {{key_dependencies}}
- Tokens: {{estimated_tokens_used_for_changes}}
```

The `Requirements:` line in the example is present because that project has `reqs/`. Omit it when `reqs/` is absent.

## Filled fields

Every field SHALL be filled before the commit. A blank or inapplicable field SHALL be `N/A`. Use `UNKNOWN` or `UNASSESSED` when that is the correct value. SHALL NOT leave a `{{...}}` placeholder in the committed message.

- **Prompt:** the verbatim user prompt that produced the change
- **Context:** what this code does
- **Justification:** why the change was made
- **Standard:** `ISO 26262:2018`
- **Applicable clauses:** the ISO 26262 parts and clauses that apply
- **ASIL:** `QM`, `A`, `B`, `C`, `D`, `UNDETERMINED`, or `N/A`. Add `(decomposed)` when ASIL decomposition per ISO 26262-9 clause 5 applies
- **Safety relevance:** `safety_related`, `non_safety_related`, or `undetermined`
- **Safety goals:** the affected safety goal IDs
- **Safety requirements:** the safety goal, functional, technical, software safety requirement, or unit design IDs this commit specifies, implements, or verifies (ISO 26262-6 bidirectional traceability). `N/A` when the change is not safety related
- **Safety mechanisms:** the affected safety mechanisms
- **Lifecycle phase:** the applicable safety lifecycle phase
- **Safety plan reference:** the safety plan identifier
- **Change ID:** the change request ID under ISO 26262-8 clause 8 change management
- **Work product:** the ISO 26262 work product changed, with part and clause, e.g. `Software unit design and implementation, ISO 26262-6:2018 clause 8`
- **Impact analysis:** one sentence on which safety requirements, work products, and verification results this change affects
- **Verification:** the test case, review, or analysis IDs that verify this change, or `PENDING` when verification is still open
- **Model:** the model that made the change
- **IDE:** `Claude` plus the Claude version when known. The version SHALL be `N/A` when it is not known
- **Code style:** the language-specific style guide in use
- **Dependencies:** the key dependencies touched or required
- **Tokens:** an integer estimate of tokens used for the changes

Every other ISO 26262 field in the template SHALL be filled with the matching value, or `N/A` when it does not apply.
