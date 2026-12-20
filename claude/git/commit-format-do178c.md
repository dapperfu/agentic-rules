---
description: "DO-178C git commit message. Use instead of the three-sentence body in git/commit-format.mdc when the project is pursuing DO-178C (the user says so, or a PSAC, DAL, or airborne software certification plan is in play). The trailer matches git/commit-format.mdc."
---

# Git Commit Message Format

## Requirement

When the project is pursuing DO-178C, every git commit message SHALL use this format instead of the three-sentence body in `git/commit-format.md`. The trailer under the tilde line SHALL be identical to the trailer in `git/commit-format.md`. A change to this trailer SHALL be copied into `git/commit-format.md` and `git/commit-format-iso26262.md`.

A project is pursuing DO-178C when the user says so, or when a Plan for Software Aspects of Certification (PSAC), a DAL assignment, or an airborne software certification plan is in play. Other certification standards SHALL use `git/commit-format-iso26262.md`.

DAL letters are not ASIL letters. DAL A is the most rigorous software level (catastrophic). DAL E is no safety effect. DO-178C calls this the software level. The field label SHALL stay `DAL`. SHALL NOT copy an ASIL letter into the DAL field.

The boilerplate below SHALL stay as written, from the subsystem line through the Satisfies, Verifies, and Derived block. A blank or inapplicable field SHALL be `N/A`, or the enumerated value that field already offers, such as `UNASSESSED`.

When the project contains a `reqs/` directory, the line immediately above the tilde line SHALL be `Requirements:` followed by the requirement IDs this commit specifies, implements, or verifies, using the same rules as `git/commit-format.md`. The boilerplate `Requirements:` block stays. When the project has no `reqs/` directory, omit that line.

Every field SHALL be filled before the commit. SHALL NOT leave a `{{...}}` placeholder in the committed message.

DO-178C git commit messages SHALL follow this format:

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
- IDE: Claude {{claude_version}}
- Code style: {{language_specific_style_guide}}
- Dependencies: {{key_dependencies}}
- Tokens: {{estimated_tokens_used_for_changes}}
```
