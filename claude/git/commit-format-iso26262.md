---
description: "Certification git commit message. Use instead of the three-sentence body in git/commit-format.mdc when the project is aiming for certification other than DO-178C (the user says so, or a safety plan, DIA, certification plan, or regulation such as ISO 26262, IEC 61508, UL 9540, or IEEE 1547 applies). DO-178C projects use git/commit-format-do178c.mdc. The trailer matches git/commit-format.mdc."
---

# Git Commit Message Format

## Requirement

When the project is aiming for certification other than DO-178C, every git commit message SHALL use this format instead of the three-sentence body in `git/commit-format.md`. A DO-178C project SHALL use `git/commit-format-do178c.md`. The trailer under the tilde line SHALL be identical to the trailer in `git/commit-format.md`. A change to this trailer SHALL be copied into `git/commit-format.md` and `git/commit-format-do178c.md`.

A project is aiming for certification when the user says so, or when a safety plan, Development Interface Agreement, certification plan, or applicable regulation is in play. Applicable regulations for this template include ISO 26262, IEC 61508, UL 9540, IEEE 1547, and any other certification standard the project is pursuing, other than DO-178C.

The boilerplate below SHALL stay as written, from the subsystem line through the Implements, Verifies, and Affects block. On a certification project that is not ISO 26262, fields that do not apply SHALL be `N/A`. SHALL NOT rewrite the boilerplate to name another standard.

When the project contains a `reqs/` directory, the line immediately above the tilde line SHALL be `Requirements:` followed by the requirement IDs this commit specifies, implements, or verifies, using the same rules as `git/commit-format.md`. The boilerplate `Requirements:` block stays. When the project has no `reqs/` directory, omit that line.

Every field SHALL be filled before the commit. A blank or inapplicable field SHALL be `N/A`, or the enumerated value that field already offers, such as `UNASSESSED`. SHALL NOT leave a `{{...}}` placeholder in the committed message.

Certification git commit messages other than DO-178C SHALL follow this format:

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
- IDE: Claude {{claude_version}}
- Code style: {{language_specific_style_guide}}
- Dependencies: {{key_dependencies}}
- Tokens: {{estimated_tokens_used_for_changes}}
```
