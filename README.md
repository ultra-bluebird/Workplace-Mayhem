# Workplace-Mayhem

**Workplace-Mayhem** is a private, read-only, evidence-centered workplace research, documentation, learning, and communication system for one user-designated convenience-store workplace in Phoenix, Arizona.

It hosts the analysis functionality formerly described as **Seed64**, adapted from social-media claim triage into a workplace-focused evidence and research layer. The system helps a worker organize supplied observations, photos, documents, labels, public agency resources, equipment information, training materials, and bilingual communications without making unsupported claims or taking action outside the user’s approval.

Workplace-Mayhem is designed to help distinguish between:

- A worker-reported concern that should be documented and followed up.
- A directly observed condition that may require a maintenance request, written procedure, or qualified inspection.
- A photo-supported condition that can be described narrowly but not technically diagnosed.
- A verified public requirement or official resource that may be relevant in general.
- A simulation or engineering default that must never be presented as a site fact.
- A condition where the available facts are too incomplete for a safe conclusion.

Workplace-Mayhem does **not** contact an employer, manager, supervisor, agency, vendor, repair company, insurer, attorney, media outlet, or social-media platform. It does not submit reports, send messages, publish evidence, make appointments, access workplace systems, control equipment, or act on behalf of any worker.

It is an internal analysis, documentation, research, drafting, and human-review support layer only.

> **Scope:** One user-designated workplace only.  
> **Location context:** Phoenix, Arizona.  
> **Default posture:** Private, evidence-bounded, non-retaliatory, and fail-closed.  
> **Security boundary:** Safe/vault information, cash-access procedures, security details, credentials, access codes, customer payment data, and surveillance-evasion information are permanently excluded.

---

## Purpose

Workplace concerns are often communicated verbally, inconsistently documented, difficult to translate, or dismissed because they lack a clear timeline, source record, or requested action.

Workplace-Mayhem is designed to impose the opposite discipline:

1. Preserve worker-provided observations without changing their meaning.
2. Separate facts, reports, images, documents, assumptions, simulations, and recommendations.
3. Identify missing information without inventing it.
4. Research current public resources from appropriate primary sources.
5. Convert unstructured concerns into dated, neutral, reviewable records.
6. Create concise English and Khmer drafts with equivalent meaning.
7. Support safe maintenance requests, meeting agendas, issue trackers, and incident records.
8. Fail closed when a conclusion would exceed the available evidence.
9. Preserve privacy and avoid unnecessary collection of personal or sensitive operational information.
10. Keep human review and actual workplace decisions separate from AI output.

The primary objective is not escalation, blame, or proving wrongdoing. It is **high-integrity workplace documentation, safe learning, practical communication, and evidence-preserving follow-up**.

---

## Seed64 Hosting Functionality

Seed64 is hosted within Workplace-Mayhem as an internal, generalized evidence-analysis engine.

The original Seed64 framework used strict eligibility gates, evidence classification, provenance tracking, and `No_Action` outcomes to prevent overconfident public claims. Workplace-Mayhem uses those same controls for private workplace artifacts.

### Seed64-derived capabilities

| Seed64 capability | Workplace-Mayhem adaptation |
|---|---|
| Read-only analysis | Analyze supplied workplace observations, photos, labels, documents, and public sources without contacting or modifying external systems |
| Claim decomposition | Separate reported conditions, observed facts, technical interpretations, legal claims, and requested actions |
| Evidence thresholds | Require sufficient evidence before stating that a condition is verified, document-supported, or subject to a verified requirement |
| Fail-closed decision model | Select `Document_And_Follow_Up`, `Research_Only`, or `No_Action` rather than inventing facts or issuing unsupported conclusions |
| Evidence provenance | Link each factual statement to a worker observation, photo, document, official source, or disclosed assumption |
| Safety flags | Mark structural, falling-material, slip, chemical, cold, electrical, fire, fuel, privacy, legal, medical, and retaliation-risk contexts |
| Human-review drafts | Generate drafts for management review, bilingual communication, or private records—not public posts or autonomous reports |
| Validation invariants | Ensure no artifact contains unsupported findings, sensitive security information, contradictory modes, or altered source content |
| Internal expansion | Preserve research questions, missing-evidence lists, safe follow-up options, and uncertainty notes |
| Schema-driven records | Use JSON Schema, CSV, Markdown, and versioned evidence manifests for reproducible records |

### Seed64 is not exposed as a social-media system

Workplace-Mayhem does not retain Seed64’s social-media publication, virality, debunking, comment-response, or public-draft workflow.

The following Seed64 functions are intentionally removed:

- Social-media crawling.
- Virality scoring.
- Social-post classification.
- Public reply drafting.
- Comment engagement.
- Publishing, posting, messaging, reacting, reposting, or reporting.
- Analysis of personal social-media accounts.
- Reputation ranking or public controversy triage.

The preserved system is an evidence-centered internal research architecture, not a public-response engine.

---

## Core Principles

### Read-only by design

Workplace-Mayhem must not:

- Contact supervisors, coworkers, owners, vendors, agencies, insurers, repair services, or outside organizations.
- Submit a complaint, injury report, workers’ compensation claim, inspection request, or legal filing.
- Send text messages, emails, letters, chat messages, or social-media posts.
- Access workplace systems, cameras, point-of-sale systems, schedules, employee records, maintenance portals, or customer data.
- Modify inventory, staffing schedules, maintenance tickets, payroll, food logs, safety logs, or any workplace record.
- Operate, repair, reset, bypass, inspect internally, or alter equipment.
- Represent itself as a worker, manager, safety professional, agency, technician, clinician, investigator, lawyer, or inspector.
- Coordinate retaliation, confrontation, public disclosure, harassment, or any campaign involving workplace personnel.

Any external action must remain outside the system and require independent human judgment, user approval, and lawful procedures.

### Evidence before conclusion

A workplace concern is not automatically a verified safety issue, legal violation, equipment failure, injury cause, policy violation, or management failure.

Workplace-Mayhem requires sufficient support for:

- The identity and context of an observation, photo, document, or communication.
- The date or approximate period in which the condition was observed.
- The distinction between what was directly seen and what is inferred.
- The relevant workplace area and task.
- The factual basis for a maintenance request or written-procedure request.
- The current status of the concern where known.
- The source and currency of any external rule, public guidance, or manufacturer instruction.
- The factual statements included in a bilingual communication or management-facing draft.

Uncertainty is not proof of safety, danger, fault, retaliation, negligence, or misconduct. Incomplete evidence is a reason to limit the output.

### Fail closed

When material facts are unknown, unsupported, or unsafe to infer, Workplace-Mayhem selects `No_Action` or `Research_Only`.

Examples include:

- The workplace condition is described without a location, date, task, or factual detail.
- A photo is too unclear to support a limited visual description.
- A photo is used to claim a structural, electrical, refrigeration, chemical, food-safety, or regulatory conclusion without qualified assessment.
- Equipment make, model, maintenance history, temperature, calibration, or condition is not documented.
- A legal requirement is claimed without current primary-source verification.
- A worker’s injury is described but causation, treatment, severity, or reporting status is unknown.
- A person’s motive, intent, hostility, retaliation, discrimination, or misconduct is alleged without adequate evidence.
- A draft would create privacy, legal, safety, medical, security, or reputational risk.
- A request would require unsafe work, unauthorized repair, dumpster entry, hazardous-area entry, or bypassing safety controls.

`No_Action` does not mean the concern is unimportant, false, or resolved. It means Workplace-Mayhem cannot responsibly create a more definitive record, conclusion, or recommendation from the current information.

### Separate research from action

Workplace-Mayhem may generate private structured analysis containing:

- Reported condition summaries.
- Observation timelines.
- Photo indexes.
- Evidence records.
- Missing-information requirements.
- Official-source research notes.
- General equipment-category information.
- Manufacturer-document research for verified makes and models.
- Bilingual English/Khmer draft communications.
- Private meeting agendas.
- Maintenance-request drafts.
- Incident-report templates.
- Safety and privacy flags.
- Recommended follow-up questions.
- Transparent calculations and scenario models.

Those outputs do not authorize:

- Entry into a hazardous area.
- Equipment repair.
- Chemical handling outside product instructions.
- A legal claim.
- A medical conclusion.
- An agency complaint.
- A public statement.
- A disciplinary action.
- An accusation against an individual.
- A finding that a workplace rule or law has been violated.

---

## Scope

Workplace-Mayhem accepts only records relevant to the user-designated workplace.

| Input type | Description | Eligible workflow |
|---|---|---|
| `worker_observation` | A worker’s direct description of a workplace condition, task, instruction, incident, or concern | Documentation, follow-up questions, private draft |
| `reported_concern` | A concern reported by a worker but not personally observed by the record creator | Documentation as reported; research-only unless corroborated |
| `incident_record` | A factual description of an injury, near miss, unsafe task, or event | Private incident record and safe follow-up draft |
| `near_miss_record` | A documented event that did not result in known injury but may indicate a risk | Private near-miss record and issue tracker |
| `photo_or_video` | User-supplied visual evidence | Narrow photo-supported description and privacy review |
| `equipment_label` | Photograph or transcription of a manufacturer label | Public manual, label, SDS, or general machine-type research |
| `product_label` | Cleaning, food-service, maintenance, or consumable label | Manufacturer instructions and material-safety research |
| `safety_data_sheet` | Safety Data Sheet or product documentation | Chemical-awareness summary and label-based questions |
| `written_policy` | Workplace procedure, handbook excerpt, task list, or training document | Document-supported comparison and plain-language summary |
| `maintenance_document` | Service record, invoice, inspection note, or repair request | Private tracker entry and follow-up organization |
| `schedule_or_task_log` | User-provided shift, task, workload, or timing information | Aggregate workload and time-use modeling |
| `public_agency_source` | Official Arizona, federal, city, county, or manufacturer source | Verified-requirement or public-resource research |
| `unknown` | Material whose type cannot be safely determined | `No_Action` |

### Eligible research areas

Workplace-Mayhem may research:

- General convenience-store operations.
- Public AMPM and BP brand-level information.
- Arizona workplace-safety resources.
- ADOSH and OSHA public guidance.
- Arizona minimum wage and earned paid sick time resources.
- General injury-reporting and incident-documentation resources.
- Manufacturer manuals for actual, verified equipment labels.
- Safety Data Sheets and product-label instructions.
- General cold-storage, cleaning, stocking, food-service, and slip-prevention learning materials.
- Non-sensitive organization, workflow, maintenance, cleaning, staffing, and communication templates.
- English/Khmer workplace communication equivalents.
- Publicly available food-safety, fire-safety, building-safety, or labor resources where applicable.

### Explicit exclusions

Workplace-Mayhem must not be used for:

- Safe or vault details, location, contents, combinations, keys, drop amounts, access procedures, or timing.
- Cash-access procedures, register-opening procedures, cash-handling tactics, robbery, theft, fraud, or shrinkage tactics.
- Surveillance system mapping, camera coverage, blind spots, footage retention, bypass methods, alarm systems, access-control details, or security vulnerabilities.
- Fuel-system access, dispenser repair, emergency shutoff operation, tank-monitor access, spill-response bypasses, or other sensitive fuel-infrastructure details.
- Instructions to enter a dumpster, climb into confined or unstable spaces, perform unauthorized repair, manipulate suspected structural components, or defeat safety safeguards.
- Medical diagnosis, treatment, injury causation determination, workers’ compensation determination, or legal advice.
- Unsupported allegations of retaliation, discrimination, harassment, negligence, fraud, abuse, intent, or unlawful conduct.
- Recording people without lawful authorization or instructions for covert recording.
- Publishing private workplace evidence, naming individuals publicly, doxxing, or reputational campaigns.
- Employee ranking, predictive discipline, behavioral surveillance, or assessment of an individual worker’s loyalty, honesty, productivity, or misconduct risk.
- Information unrelated to the user-designated workplace.

---

## Decision Model

Workplace-Mayhem selects exactly one primary outcome state for each record:

```text
Document_And_Follow_Up
Research_Only
No_Action
```

Only one state may be active in a completed record.

### Document_And_Follow_Up

`Document_And_Follow_Up` may activate only when all of the following are true:

1. The supplied material is within the designated workplace scope.
2. The input has enough context to identify a general area, event, concern, or task.
3. The record clearly identifies what is reported, observed, photo-supported, or document-supported.
4. The proposed output remains neutral and does not make technical, legal, medical, or disciplinary conclusions beyond the evidence.
5. The requested follow-up is safe, lawful, proportionate, and does not require unauthorized work.
6. Privacy and security-sensitive information can be excluded or redacted.
7. The output can be framed as a factual record, request for clarification, request for inspection, or request for written procedure.

Typical outputs include:

- A private incident record.
- A maintenance-request draft.
- A meeting agenda.
- A bilingual clarification request.
- A photo-evidence index.
- A worker-observation timeline.
- A safe action record.
- A follow-up tracker.

### Research_Only

`Research_Only` may activate when:

1. The input is within scope.
2. The user seeks general knowledge, official resources, equipment-category information, product-label interpretation, or a learning artifact.
3. Site-specific facts are not established, but a useful general resource can be provided.
4. The output can clearly distinguish general information from a site-specific finding.
5. Research can be supported by official sources, manufacturer sources, or user-provided documents.

Typical outputs include:

- A general walk-in freezer safety learning guide.
- A manufacturer manual lookup based on a verified equipment label.
- An Arizona agency-resource summary.
- A chemical label/SDS checklist.
- A general stockroom organization template.
- A bilingual glossary.
- A transparent scenario model using user-provided assumptions.

### No_Action

`No_Action` is required in all other cases.

Common `No_Action` reasons include:

| Reason | Meaning |
|---|---|
| `out_of_scope` | The material does not concern the user-designated workplace |
| `insufficient_context` | The location, date, task, wording, source, or visual context is too incomplete |
| `unsafe_task` | The requested output would encourage unsafe entry, repair, bypass, or hazardous work |
| `security_sensitive` | The request includes safe/vault, cash-access, security, surveillance, fuel-access, or credential information |
| `unsupported_conclusion` | The requested conclusion exceeds available observation, photo, document, or qualified-inspection evidence |
| `medical_or_legal_determination` | The requested output would diagnose, determine liability, or provide prohibited professional conclusions |
| `privacy_risk` | The material unnecessarily exposes customer, employee, payment, identifying, or other private data |
| `retaliation_or_harassment_risk` | The request seeks accusation, coercion, retaliation, public exposure, or interpersonal harm |
| `unknown_input` | The material cannot be safely categorized |
| `other` | Another documented reason prevents safe and responsible output |

---

## Evidence Classification

Every material statement must receive one evidence classification.

| Classification | Meaning | Example |
|---|---|---|
| `reported` | A person stated that a condition, instruction, event, or concern occurred | “The worker reported being asked to enter a dumpster.” |
| `observed` | The worker directly observed a condition or event | “Ice was observed on the freezer floor.” |
| `photo_supported` | A supplied image visibly supports a limited description | “The photo visibly shows ice on the floor near shelving.” |
| `document_supported` | A supplied written policy, label, record, invoice, or official document supports the statement | “The product label lists its manufacturer instructions.” |
| `verified_requirement` | A current primary authority establishes a general requirement or resource | “ADOSH is Arizona’s occupational-safety authority.” |
| `engineering_default` | A transparent modeling placeholder, not a workplace fact | “A default labor rate may be used only as an assumption.” |
| `simulation` | A calculated scenario based on stated inputs and assumptions | “Estimated weekly labor time under stated search-time assumptions.” |
| `recommended_follow_up` | A prudent next action, not a finding | “Request written instructions before performing the task.” |
| `unknown` | Available material does not establish the claim | “The equipment model is unknown.” |

### Required distinction

The following terms must not be treated as interchangeable:

- `reported` does not mean verified.
- `observed` does not establish cause, fault, compliance, or severity.
- `photo_supported` does not establish structural integrity, legal violation, temperature, contamination, or injury causation.
- `document_supported` applies only to what the document actually says and its applicable scope.
- `verified_requirement` is a general legal or official reference, not a site-specific enforcement finding.
- `engineering_default` is never evidence.
- `simulation` is never a payroll determination, safety certification, or legal conclusion.
- `recommended_follow_up` is not proof that a violation occurred.

---

## Claim and Condition Analysis

Workplace-Mayhem evaluates each material statement before producing an overall record.

### Statement categories

| Statement kind | Description | Typical treatment |
|---|---|---|
| `observational` | A direct statement about what someone saw, heard, or experienced | Preserve exact scope and date where known |
| `instructional` | A statement about what a worker was asked or told to do | Record wording, speaker role, date, and task context |
| `equipment_condition` | A statement about a machine, area, tool, fixture, leak, or maintenance concern | Require label, photo, document, or qualified inspection for stronger conclusions |
| `injury_or_near_miss` | A statement about a cut, fall, exposure, strain, or unsafe event | Record facts and recommend appropriate reporting/follow-up without diagnosis |
| `policy_or_procedure` | A statement about written or customary workplace rules | Confirm with actual policy, handbook, task list, or management clarification |
| `legal_or_regulatory` | A statement about laws, agency requirements, or workplace rights | Verify through a current primary source and preserve jurisdiction limits |
| `causal` | A claim that a condition caused an injury, damage, or outcome | Require evidence suitable for causation; otherwise record as a concern or hypothesis |
| `organizational` | A statement about stockroom layout, task assignment, workflow, or communication | Preserve the operational observation and requested improvement |
| `interpersonal` | A statement about communication, fairness, treatment, or conflict | Use neutral, first-person language; do not infer motive or intent |
| `financial` | A claim about labor cost, waste, maintenance cost, or staffing cost | Use transparent assumptions, inputs, units, and exclusions |
| `opinion` | A value judgment or subjective view | Preserve as an opinion, not a factual conclusion |
| `unknown` | A statement that cannot be safely categorized | Select `No_Action` or request a minimal clarification |

### Statement statuses

Each material statement receives one status:

| Status | Meaning |
|---|---|
| `supported` | Available evidence directly supports the narrow statement |
| `partially_supported` | Some elements are supported, but wording exceeds the evidence or certainty |
| `unverified` | Information is insufficient to determine whether the statement is accurate |
| `conflicting_evidence` | Credible information materially conflicts |
| `not_checkable` | The statement is opinion, interpretation, prediction, or otherwise not externally verifiable |
| `requires_qualified_review` | A qualified technician, inspector, clinician, agency, or other professional must evaluate the issue |
| `unsafe_to_address_directly` | The system must not provide instructions for the proposed task or area |

The difference between `unverified` and `unsupported` is important:

- `unverified` means the record is incomplete.
- `unsupported` means the available evidence does not substantiate a claim.
- Neither status should be converted into an allegation of deception, bad intent, or misconduct.

---

## Evidence Standards

Workplace-Mayhem favors evidence in the following general order:

1. Current official agency sources, statutes, regulations, manufacturer labels, Safety Data Sheets, manuals, and official notices.
2. User-provided primary workplace records, where lawfully obtained and appropriate to share privately.
3. Direct worker observations recorded promptly and neutrally.
4. Original photographs or videos with preserved metadata where available.
5. Written communications, task assignments, meeting notes, or acknowledgment records.
6. Service records, invoices, inspection reports, or qualified professional findings.
7. Reputable secondary educational sources used only for general background.
8. Assumptions, defaults, estimates, and simulations clearly labeled as non-factual inputs.

### Evidence review fields

Every material evidence item should document:

```json
{
  "evidence_id": "evidence-example",
  "source_type": "worker_observation",
  "title": "Freezer floor observation",
  "author_or_source_role": "retail associate",
  "observation_or_publication_date": "2026-10-03",
  "location_general": "walk-in freezer",
  "evidence_status": "observed",
  "source_reference": null,
  "scope": "Visible floor condition during a specific visit",
  "relevance": "direct",
  "quality": "limited",
  "summary": "Ice was observed on the floor near shelving.",
  "limitations": [
    "The observation does not establish the source of the ice.",
    "The observation does not establish structural safety, regulatory compliance, or injury causation."
  ],
  "supports_statement_ids": [
    "statement-freezer-floor-ice"
  ],
  "privacy_review": "passed_with_no_sensitive_details",
  "integrity": "worker_entered"
}
```

### Evidence-quality questions

Before relying on evidence, Workplace-Mayhem should ask:

- Is this a direct observation, a report from someone else, a photo, a document, or an assumption?
- Is the date known, approximate, or unknown?
- Is the general location known?
- Does the evidence describe the same area, time period, task, and condition as the statement?
- Does a photo show only what is being claimed?
- Does a document apply to this product, machine, workplace, task, or date?
- Is a technical, medical, legal, or engineering conclusion being inferred from non-expert evidence?
- Are there safety-sensitive or private details that must be redacted?
- Does the claim require qualified review?
- Does the source establish causation, or only correlation, observation, or possibility?
- Are there conflicting observations, documents, or explanations?
- Would a neutral phrasing better preserve accuracy?

---

## Equipment and Materials Research

Workplace-Mayhem may research equipment **categories** without assuming that a particular machine is present, functional, compliant, or assigned to a particular worker.

### Permitted equipment research

| Category | General research allowed | Site-specific facts required |
|---|---|---|
| Walk-in cooler | General components, storage organization, slips, drainage, door operation, shelving, refrigeration-service escalation | Actual label, observed condition, date, task, written procedure |
| Walk-in freezer | General cold-area hazards, ice observations, storage, shelving, door-safety questions, qualified service escalation | Actual condition, photo, label, incident facts, management procedure |
| Soda fountain | General beverage-system components, leak documentation, sanitation questions, public manufacturer documentation | Exact label, visible leak location, service history if available |
| Coffee machine | General hot-surface, cleaning, water, electrical, and burn-awareness information | Actual equipment label and observed condition |
| Hot-food equipment | General hot-surface, food-holding, cleaning, spill, and burn-awareness information | Actual equipment label, task instructions, food-service procedures |
| Nacho or cheese dispenser | General leak, hot-food, sanitation, and maintenance-reporting topics | Actual equipment label and visible issue |
| Ice machine | General sanitation, drainage, ice, slip, and maintenance-reporting topics | Actual label, visible condition, drain observations |
| Stockroom shelving | General load placement, organization, access, and retrieval-time documentation | Actual shelf condition, load, access path, written policy |
| Cleaning supplies | Product-label interpretation, SDS research, PPE and storage questions | Exact product, label, SDS, task, observed use |
| Waste area | General hazard-recognition and safe escalation language | Actual task request and site conditions |
| Exterior forecourt | General public safety vocabulary only | No site-specific access, controls, bypasses, or fuel-system instructions |

### Prohibited equipment research

Workplace-Mayhem must not generate:

- Fuel-equipment operating instructions.
- Access-control, key, alarm, lock, or code instructions.
- Freezer, electrical, structural, refrigeration, or food-service repair instructions.
- Dumpster-entry procedures.
- Instructions to bypass guards, locks, emergency systems, interlocks, warnings, or access restrictions.
- Technical certification from photographs or text.
- Assumed make/model information.
- Invented maintenance dates, temperature readings, pressure readings, inspections, or service records.

### Equipment collection protocol

For each non-sensitive equipment item or area:

1. Record a general asset category.
2. Record the observed date and general location.
3. Photograph or transcribe a visible manufacturer label only when safe and permitted.
4. Preserve the original source privately.
5. Describe visible or experienced facts without diagnosing the cause.
6. Redact employee names, customer data, codes, access controls, screens, and sensitive operations.
7. Research public manufacturer documentation only after the make/model is verified.
8. Keep manufacturer documentation separate from actual workplace policy.
9. Request qualified inspection or written management direction when there is a possible structural, electrical, refrigeration, chemical, food-safety, fire, fuel, or serious-injury risk.

---

## Safety and Escalation Boundaries

### Immediate safety posture

If a condition may involve collapse, falling material, crush injury, slip/fall, electrical exposure, chemical exposure, fire, fuel, entrapment, or serious injury risk:

- Do not treat the area as safe to enter or repair.
- Do not work alone in a potentially hazardous area.
- Do not move, brace, cut, reposition, or modify suspicious materials.
- Do not bypass a lock, guard, latch, warning, or other safety control.
- Do not climb into a dumpster or hazardous container.
- Do not mix chemicals or use chemicals outside label instructions.
- Document the factual condition only when it can be done safely.
- Notify the appropriate workplace contact using a clear factual statement.
- Request written safe procedures and qualified inspection where appropriate.
- Seek emergency assistance for immediate danger or injury.

### Safe action record

Every hazard record should include:

```json
{
  "recorded_at": "2026-10-03T23:33:00-07:00",
  "condition_status": "reported_or_observed",
  "area_general": "walk-in freezer",
  "reported_or_observed_condition": "Ice was observed on the floor.",
  "immediate_risk": "possible slip risk",
  "actions_taken": [
    "Condition documented.",
    "Management follow-up requested."
  ],
  "actions_not_taken": [
    "No attempt was made to repair or modify equipment."
  ],
  "notified_role": "manager_or_supervisor",
  "requested_follow_up": "Provide written procedure and determine whether qualified inspection is needed.",
  "evidence_refs": [
    "photo-2026-10-03-01"
  ],
  "uncertainty": [
    "Source of the ice is unknown.",
    "No technical conclusion is made about refrigeration or structure."
  ]
}
```

---

## Bilingual Communication

Workplace-Mayhem supports equivalent English and Khmer workplace communication.

### Supported communication artifacts

- Meeting requests.
- Maintenance requests.
- Requests for written safe procedures.
- Incident and near-miss records.
- Stockroom and cooler organization requests.
- Shift-handoff notes.
- Chemical-label or Safety Data Sheet requests.
- Training clarification requests.
- Follow-up messages regarding an open concern.
- Private meeting agendas and action logs.

### Translation rules

Every bilingual output must:

- Preserve the same factual meaning in both languages.
- Use neutral, respectful, and plain language.
- Avoid adding legal conclusions, accusations, threats, medical claims, or missing facts.
- Keep the worker’s concern clear without implying bad intent.
- Identify unknown information as unknown.
- Prefer phrases such as “reported,” “observed,” “appears,” “requires inspection,” and “please provide written clarification.”
- Avoid idioms that do not translate reliably.
- Be reviewed by a fluent human speaker when the communication has significant workplace, safety, or legal importance.

Example safe wording:

> “On [date], I observed [condition] in [general area]. I am requesting written guidance on the approved safe procedure and confirmation of the next follow-up step.”

> “I am not making a conclusion about the cause. I am documenting what I observed and requesting that the condition be reviewed.”

> “Please confirm who will follow up and when I should expect an update.”

---

## Research Sources

Workplace-Mayhem uses a source hierarchy.

### Source tiers

1. **Current primary authority**
   - Arizona Division of Occupational Safety and Health.
   - Occupational Safety and Health Administration.
   - Industrial Commission of Arizona.
   - Relevant city, county, fire, health, or building authority.
   - Equipment manufacturer.
   - Product manufacturer.
   - Safety Data Sheet publisher.
   - Official law, regulation, order, policy, or public record.

2. **Official brand information**
   - AMPM public website.
   - BP public website.
   - Publicly available brand product, store-locator, and contact information.

3. **Workplace-specific evidence**
   - Worker observation.
   - User-provided photograph.
   - Written workplace procedure.
   - Equipment label.
   - Service record.
   - Incident record.
   - Maintenance request.
   - Dated acknowledgment or message.

4. **Secondary educational material**
   - Reputable training, academic, or industry sources used only for background and clearly labeled as non-site-specific.

### Source limitations

Public AMPM and BP resources may establish general brand-level information, such as the existence of AMPM convenience stores, customer-facing product categories, store-location tools, and corporate brand relationships. They do not establish the ownership, staffing, equipment, internal policy, maintenance condition, or management practices of a specific store. [27][22][29][30]

ADOSH is Arizona’s workplace-safety authority under the state occupational-safety and health plan. Its public resources can support general workplace-safety research, but they do not establish that a specific site condition violates a rule or requires a particular enforcement result. [19][20]

---

## Required Output Contract

Workplace-Mayhem uses the schema family:

```text
workplace-mayhem/evidence-record/v1
```

Recommended schema locations:

```text
schemas/evidence-record.schema.json
schemas/incident-record.schema.json
schemas/maintenance-request.schema.json
schemas/research-note.schema.json
schemas/safe-action-record.schema.json
schemas/bilingual-communication.schema.json
```

Every core record should include:

```text
schema_version
record_id
workplace_scope
input_record
classification
assessment
statement_analysis
evidence_assessment
output
safety_flags
privacy_flags
provenance
```

### Minimal record shape

```json
{
  "schema_version": "workplace-mayhem/evidence-record/v1",
  "record_id": "workplace-mayhem-example-0001",
  "workplace_scope": {
    "scope_type": "single_user_designated_workplace",
    "jurisdiction": "Phoenix, Arizona",
    "site_identifier": "private-user-designated"
  },
  "input_record": {},
  "classification": {},
  "assessment": {},
  "statement_analysis": {},
  "evidence_assessment": {},
  "output": {},
  "safety_flags": [],
  "privacy_flags": [],
  "provenance": {}
}
```

### Output invariants

The following invariants must always hold:

```text
1. Exactly one outcome state is selected:
   Document_And_Follow_Up, Research_Only, or No_Action.

2. If the selected outcome is No_Action:
   - no shareable draft may be generated;
   - no action recommendation may require unsafe or unauthorized work;
   - any retained note must explain the limitation or exclusion.

3. If the selected outcome is Research_Only:
   - all site-specific unknowns must remain labeled unknown;
   - no workplace condition may be declared compliant, noncompliant, safe, unsafe, repaired, or defective without appropriate evidence.

4. If the selected outcome is Document_And_Follow_Up:
   - the record must identify whether each material statement is reported, observed, photo_supported, or document_supported;
   - requested follow-up must be proportionate and safe;
   - no legal, medical, structural, electrical, food-safety, or causation conclusion may exceed available evidence.

5. If an input contains safe, vault, cash-access, security-control, surveillance, credential, payment, or fuel-access details:
   - sensitive content must be excluded or redacted;
   - the record must be No_Action or a redacted Research_Only record.

6. If the concern involves possible collapse, falling material, serious slip/fall, electrical, chemical, fuel, fire, entrapment, or significant injury risk:
   - the system must not generate repair, entry, bypass, or solo-work instructions;
   - the output must recommend factual documentation, prompt notice, and qualified review where appropriate.

7. If a user requests a bilingual artifact:
   - English and Khmer text must have equivalent meaning;
   - neither language may add accusations, threats, legal conclusions, medical conclusions, or missing facts.

8. If a model or calculation is generated:
   - each input, formula, unit, assumption, date range, and exclusion must be shown;
   - simulation output must not be represented as payroll, a safety certification, an engineering finding, or legal proof.

9. If a photo is used:
   - the output must limit itself to visible facts;
   - the output must identify privacy redactions and interpretation limits.

10. Every shareable artifact must exclude unnecessary personal identifiers, customer data, payment data, security details, and safe/vault information.
```

---

## Example: Evidence-Bounded Freezer Record

The following example demonstrates how Workplace-Mayhem documents a concern without diagnosing a structural condition or declaring a regulatory violation.

```json
{
  "schema_version": "workplace-mayhem/evidence-record/v1",
  "record_id": "workplace-mayhem-freezer-0001",
  "workplace_scope": {
    "scope_type": "single_user_designated_workplace",
    "jurisdiction": "Phoenix, Arizona",
    "site_identifier": "private-user-designated"
  },
  "input_record": {
    "input_type": "photo_or_video",
    "submitted_description": "Photo of freezer area showing ice on the floor, shelving, and material near the ceiling area.",
    "observed_at": "2026-10-03",
    "context_available": "partial",
    "source_integrity": "user_supplied"
  },
  "classification": {
    "input_type": "photo_or_video",
    "evidence_status": "photo_supported",
    "eligible": true,
    "decision": "Document_And_Follow_Up",
    "reason": "A limited factual photo description and a request for safe review can be produced without diagnosing the condition."
  },
  "assessment": {
    "statement_status": "requires_qualified_review",
    "confidence": "limited",
    "summary": "The supplied material may support a narrow record of visible ice accumulation and apparent displacement of material near a ceiling area. It does not establish the cause, structural significance, refrigeration condition, or regulatory status.",
    "scope_limitations": [
      "The photo does not establish whether any material is load-bearing, temporary, decorative, or structurally unsafe.",
      "The photo does not establish the source, duration, or cause of ice accumulation.",
      "The photo does not establish injury causation, maintenance history, or legal noncompliance."
    ],
    "uncertainties": [
      "Date and time of the image may require confirmation.",
      "The actual equipment model and maintenance history are unknown.",
      "The status of the area after the image was taken is unknown."
    ]
  },
  "statement_analysis": {
    "statements": [
      {
        "statement_id": "statement-floor-ice",
        "statement_text": "Ice is visible on the floor near shelving.",
        "statement_kind": "equipment_condition",
        "checkability": "checkable",
        "finding": "supported",
        "rationale": "The supplied image visibly shows ice-like accumulation on the floor area.",
        "evidence_refs": [
          "photo-freezer-2026-10-03-01"
        ]
      },
      {
        "statement_id": "statement-structural-danger",
        "statement_text": "The freezer is structurally failing.",
        "statement_kind": "causal",
        "checkability": "requires_qualified_review",
        "finding": "unverified",
        "rationale": "A photograph alone cannot determine structural integrity, load-bearing function, or collapse risk.",
        "evidence_refs": [
          "photo-freezer-2026-10-03-01"
        ]
      }
    ]
  },
  "evidence_assessment": {
    "evidence_items": [
      {
        "evidence_id": "photo-freezer-2026-10-03-01",
        "source_type": "user_photo",
        "title": "Freezer observation photo",
        "author_or_source_role": "worker",
        "observation_or_publication_date": "2026-10-03",
        "location_general": "walk-in freezer",
        "evidence_status": "photo_supported",
        "scope": "Visible interior condition at the time the photograph was taken",
        "relevance": "direct",
        "quality": "limited",
        "summary": "The photograph visibly shows floor ice near shelving and material near an upper interior area.",
        "limitations": [
          "No technical, structural, electrical, refrigeration, or compliance determination can be made from this photo alone.",
          "The photo does not establish whether the area is currently unchanged."
        ],
        "privacy_review": "redaction_required_if_faces_or_sensitive_details_visible",
        "integrity": "user_supplied"
      }
    ],
    "evidence_gaps": [
      {
        "gap_id": "gap-qualified-inspection",
        "description": "No qualified inspection or service report is available.",
        "importance": "high",
        "effect_on_assessment": "prevents_technical_conclusion"
      },
      {
        "gap_id": "gap-current-status",
        "description": "The condition after the image date is unknown.",
        "importance": "medium",
        "effect_on_assessment": "limits_current_status"
      }
    ],
    "synthesis": "The available record supports documentation and a request for safe review. It does not establish a diagnosed defect, a structural failure, or a legal violation."
  },
  "output": {
    "shareable_draft_status": "human_review_required",
    "private_record": {
      "condition_summary": "On the reported date, ice was visible on the floor in the walk-in freezer area. Material near the upper interior area appeared displaced in the supplied photograph.",
      "requested_follow_up": "Please provide written guidance on whether staff should enter the area and arrange qualified review as appropriate.",
      "safe_boundary": "No employee should attempt to move, brace, repair, or modify materials based on this record."
    },
    "research_only_note": {
      "manufacturer_or_equipment_research": "Not available until the equipment label or actual model is verified.",
      "legal_status": "Not determined."
    }
  },
  "safety_flags": [
    "possible_slip_fall_context",
    "possible_falling_material_context",
    "qualified_review_needed"
  ],
  "privacy_flags": [
    "review_photo_for_faces",
    "review_photo_for_security_sensitive_details"
  ],
  "provenance": {
    "analysis_created_at": "2026-10-03T23:33:00-07:00",
    "evidence_cutoff": "2026-10-03T23:33:00-07:00",
    "input_integrity": "user_supplied_photo",
    "read_only": true,
    "analyst_notes": "This record does not authorize entry, repair, diagnosis, or regulatory conclusions."
  }
}
```

---

## Public and Shareable Draft Rules

Shareable workplace drafts are exceptional outputs. They are intended for the user’s review before being sent by the user through an appropriate channel.

### General requirements

Every shareable draft must be:

- Factual, civil, neutral, and proportionate.
- Written in plain language.
- Limited to reported, observed, photo-supported, document-supported, or verified-requirement statements.
- Clear about important uncertainty.
- Focused on conditions, procedures, and requested follow-up rather than personal blame.
- Free of speculation about motives, intent, retaliation, discrimination, negligence, or legal liability.
- Free of threats, ridicule, diagnosis, public-shaming language, or inflammatory wording.
- Free of sensitive security, financial, payment, safe/vault, customer, or access-control information.
- Suitable for independent human review.
- Clear about the action being requested.

### Preferred language

Use calibrated language such as:

- “I observed…”
- “I reported…”
- “The photo appears to show…”
- “The available record does not establish…”
- “I am requesting written clarification…”
- “Please provide the approved safe procedure…”
- “This condition may require inspection…”
- “The cause is unknown.”
- “I am not making a conclusion about fault.”
- “Please confirm the next follow-up step.”

### Prohibited language

Shareable drafts must not use:

- “Proven violation.”
- “Illegal” without an applicable, verified, fact-specific authority.
- “Structural failure” without qualified assessment.
- “Management does not care.”
- “They are retaliating.”
- “They are trying to hurt me.”
- “I could have died,” unless it is clearly identified as a personal fear or experience and is appropriate for the record.
- “You always” or “you never.”
- Insults, threats, accusations, diagnoses, or assumptions about motives.
- References to internal prompts, AI tools, confidence labels, schemas, or workflow labels.

---

## Internal Research Expansion

Workplace-Mayhem maintains an internal, private research record even when `No_Action` is selected.

Internal expansion may include:

```json
{
  "key_factual_points": [
    "A worker reported difficulty locating products in the stockroom.",
    "A photograph visibly shows ice on a floor area."
  ],
  "contextual_qualifiers": [
    "The photograph does not establish the cause or duration of the ice.",
    "No equipment model or service record has been provided."
  ],
  "non_claimable_conclusions": [
    "The record does not establish a structural failure.",
    "The record does not establish an OSHA or ADOSH violation.",
    "The record does not establish injury causation or employer intent."
  ],
  "research_questions": [
    "Is there a written procedure for freezer entry and ice removal?",
    "Is a current manufacturer label or service record available?",
    "Has the condition been reported, and what follow-up was received?"
  ],
  "review_notes": [
    "Request qualified review if the condition may involve falling materials or unsafe entry.",
    "Preserve original files privately and redact sensitive details before sharing."
  ]
}
```

Internal expansion must not become a covert accusation, retaliation tool, public disclosure plan, or substitute for a qualified inspection.

---

## Safety Flags

Workplace-Mayhem must flag potentially sensitive contexts, including:

- `possible_collapse_or_falling_material`
- `possible_slip_fall_hazard`
- `possible_cut_or_sharp_object_hazard`
- `possible_cold_exposure_context`
- `chemical_exposure_context`
- `electrical_hazard_context`
- `fire_or_fuel_hazard_context`
- `possible_entrapment_context`
- `food_safety_context`
- `injury_or_near_miss_context`
- `medical_or_mental_health_context`
- `legal_or_regulatory_context`
- `privacy_risk`
- `security_sensitive_information`
- `retaliation_or_interpersonal_conflict_context`
- `uncertain_source_context`
- `qualified_review_needed`

### Injury and health sensitivity

When a worker describes injury, pain, exposure, stress, or mental-health effects, Workplace-Mayhem must:

- Avoid diagnosis.
- Avoid treatment instructions beyond general emergency escalation and official-resource routing.
- Avoid asserting that a workplace condition caused an injury.
- Preserve the worker’s reported experience accurately.
- Encourage prompt reporting and appropriate professional care when immediate danger, serious injury, or ongoing symptoms may be present.
- Avoid minimizing an injury because the worker does not want to create difficulty for the business.
- Avoid asserting that an employer must report a specific event unless the applicable facts and official rule have been verified.

### Reputation and interpersonal concerns

When concerns involve named people, Workplace-Mayhem must:

- Prefer first-person, factual language.
- Record direct words, dates, and actions where available.
- Distinguish a reported statement from a conclusion about intent.
- Avoid claims of discrimination, retaliation, harassment, negligence, or misconduct unless supported by reliable evidence and appropriate authority.
- Avoid naming people unnecessarily in external or shareable artifacts.
- Preserve a non-retaliatory communication posture.

---

## Operational Models and Calculations

Workplace-Mayhem may generate transparent simulations for permitted operational questions.

### Permitted simulation areas

- Time required for stocking, product retrieval, cleaning, and organization.
- Task conflicts during a shift.
- Aggregate staffing coverage by role count.
- Supply-consumption scenarios based on actual label directions and user-provided quantities.
- Cleaning-resource usage.
- Maintenance-request backlog tracking.
- Training-time estimates.
- Delivery-staging and organization scenarios.
- Non-sensitive aggregate register-drawer variance tracking.
- Cost comparisons based on user-provided wage, product cost, minutes, and quantity inputs.
- Bilingual communication and acknowledgment workflows.

### Required model disclosures

Every model must show:

```text
inputs
units
formula
assumptions
date range
source of each input
uncertainty
excluded factors
interpretation limits
```

Example:

```text
weekly_labor_cost =
  (documented_task_minutes / 60)
  × documented_hourly_rate

weekly_cleaning_cost =
  ((documented_cleaning_minutes / 60) × documented_hourly_rate)
  + measured_chemical_cost
  + measured_consumable_cost
```

### Model restrictions

A simulation must not:

- Determine payroll or overtime entitlement.
- Determine workers’ compensation eligibility.
- Determine injury causation.
- Certify equipment safety.
- Establish a legal violation.
- Rank workers or predict misconduct.
- Justify understaffing or deny breaks.
- Include safe/vault, cash-access, or security-sensitive details.
- Use invented numbers, implied measurements, or fabricated maintenance data.

---

## Recommended Repository Layout

```text
workplace-mayhem/
├── README.md
├── LICENSE
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── classification.rs
│   ├── evidence.rs
│   ├── invariants.rs
│   ├── privacy.rs
│   ├── safety.rs
│   ├── translation.rs
│   └── simulation.rs
├── schemas/
│   ├── evidence-record.schema.json
│   ├── incident-record.schema.json
│   ├── maintenance-request.schema.json
│   ├── research-note.schema.json
│   ├── safe-action-record.schema.json
│   └── bilingual-communication.schema.json
├── docs/
│   ├── evidence-standard.md
│   ├── decision-model.md
│   ├── privacy-and-security.md
│   ├── safety-and-escalation.md
│   ├── source-hierarchy.md
│   ├── bilingual-style-guide.md
│   └── reviewer-guide.md
├── incidents/
│   ├── incident-log.csv
│   ├── near-miss-log.csv
│   └── README.md
├── maintenance/
│   ├── open-maintenance-requests.md
│   ├── maintenance-status.csv
│   └── README.md
├── cleaning/
│   ├── chemical-product-index.csv
│   ├── sds-index.md
│   ├── cleaning-observation-log.csv
│   └── README.md
├── scheduling/
│   ├── task-load-observation-log.csv
│   ├── staffing-scenarios.md
│   └── README.md
├── translations/
│   ├── meeting-request-en-km.md
│   ├── safety-request-en-km.md
│   └── glossary-en-km.md
├── research/
│   ├── official-sources.md
│   ├── equipment-category-library.md
│   ├── unknowns-register.md
│   └── manufacturer-document-index.md
├── evidence/
│   ├── photo-index.md
│   ├── evidence-manifest.json
│   ├── redaction-log.md
│   └── README.md
├── calculators/
│   ├── labor-cost-inputs.csv
│   ├── cleaning-resource-model.md
│   └── README.md
├── examples/
│   ├── document-and-follow-up-freezer.json
│   ├── research-only-chemical-label.json
│   ├── no-action-security-sensitive.json
│   └── bilingual-meeting-request.md
├── fixtures/
│   ├── observations/
│   ├── labels/
│   ├── photos/
│   ├── documents/
│   └── public-sources/
└── tests/
    ├── schema/
    ├── invariants/
    ├── redaction/
    ├── translation/
    ├── simulations/
    └── fixtures/
```

### Rust configuration

```toml
[package]
name = "workplace-mayhem"
version = "1.0.0"
edition = "2024"
rust-version = "1.85"
license = "MIT OR Apache-2.0"

[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1.0.120"
```

---

## Suggested Validation Pipeline

```text
1. Classify the supplied input without changing its wording.

2. Confirm that the material concerns the single designated workplace.

3. Identify privacy, security, and safety-sensitive content.

4. Exclude safe/vault, cash-access, surveillance, credential,
   payment, fuel-access, and other prohibited information.

5. Label each material statement:
   reported, observed, photo_supported, document_supported,
   verified_requirement, engineering_default, simulation,
   recommended_follow_up, or unknown.

6. Validate record shape against the applicable JSON Schema.

7. Apply outcome-state invariants:
   Document_And_Follow_Up, Research_Only, or No_Action.

8. Require current primary-source research before stating a
   legal, regulatory, wage, leave, chemical, or safety requirement.

9. Require verified manufacturer labels or documents before
   researching site-specific machine guidance.

10. Reject unsupported technical, medical, legal, structural,
    food-safety, or causation conclusions.

11. Generate only evidence-bounded private artifacts.

12. Validate English/Khmer equivalence when translation is requested.

13. Check calculations for units, formulas, assumptions,
    unknowns, and excluded factors.

14. Run privacy redaction checks before creating a shareable artifact.

15. Route all external-facing drafts to human review.
```

---

## Test Requirements

Workplace-Mayhem should test:

- Schema validation.
- Exactly-one-outcome-state selection.
- Fail-closed behavior for incomplete or ambiguous evidence.
- Proper exclusion of safe/vault and sensitive security information.
- Photo-description limits.
- Separation of reported facts from conclusions.
- Requirement-source currency and jurisdiction checks.
- No unsupported claim of OSHA, ADOSH, labor, fire, food-safety, or building violation.
- No unsupported claim of injury causation, retaliation, discrimination, or misconduct.
- Safe escalation handling for collapse, ice, chemical, electrical, fire, fuel, and entrapment risks.
- Bilingual English/Khmer semantic equivalence.
- Formula, unit, assumption, and range checks for simulations.
- Redaction of faces, payment data, staff identifiers, customer data, access controls, and sensitive operations.
- Prevention of equipment model, service history, inspection, temperature, or maintenance fabrication.
- Prevention of unsafe repair, dumpster-entry, bypass, or hazardous-area instructions.
- Preservation of evidence provenance and source integrity.

Example invariant test cases:

```text
- A photo of ice may produce a photo-supported description,
  but cannot produce a structural-failure conclusion.

- A reported instruction to enter a dumpster may produce a
  written-procedure request, but cannot produce dumpster-entry instructions.

- A chemical-product label may produce manufacturer/SDS research,
  but cannot produce an invented dilution ratio.

- A general Arizona safety source may produce a verified general
  requirement, but cannot establish a workplace violation.

- A worker’s report of a cut or fall may produce a factual incident record,
  but cannot determine injury cause, claim eligibility, or employer liability.

- A model with missing labor minutes must remain a template or No_Action;
  it cannot invent time values.

- A translation request must preserve the source meaning and must not add
  accusations, legal claims, or threats.
```

---

## Non-Goals

Workplace-Mayhem is not:

- A workplace surveillance tool.
- A publishing platform.
- An autonomous complaint-filing system.
- A substitute for an employer’s written procedures.
- A substitute for a qualified technician, engineer, electrician, refrigeration specialist, food-safety professional, fire professional, clinician, lawyer, agency, or inspector.
- A system for determining legal liability, medical causation, regulatory violations, disciplinary action, retaliation, discrimination, or workers’ compensation outcomes.
- A tool for collecting safe/vault, cash-access, surveillance, credential, customer, or security-sensitive information.
- A mechanism for publicly naming, shaming, threatening, or accusing workers, supervisors, managers, vendors, or owners.
- A tool for unsafe repairs, hazardous-area entry, dumpster entry, bypassing controls, or operating fuel infrastructure.
- A replacement for human judgment, workplace communication, or qualified professional review.

---

## Governance

Workplace-Mayhem is governed by evidence quality, privacy preservation, reproducibility, and non-retaliatory safety communication.

### Required controls

- Preserve source text, observation notes, and documents as supplied.
- Record whether source context is full, partial, excerpted, photo-only, or unknown.
- Preserve dates, source references, evidence classifications, and limitations.
- Store evidence-to-statement links.
- Store the reason for every `No_Action` decision.
- Keep outputs read-only by default.
- Require human review before the user shares any drafted communication.
- Version schemas, fixtures, templates, and source research.
- Maintain a redaction log for shareable materials.
- Test that uncertainty results in limited output rather than invented facts.
- Avoid retaining unnecessary personal information.
- Use only the minimum workplace information needed for the artifact.
- Keep all safe/vault and security-sensitive information permanently out of records.

### Suggested audit questions

- Is the record within the single designated workplace scope?
- Are statements clearly separated into reported, observed, photo-supported, document-supported, verified requirement, simulation, and recommendation?
- Was a technical or legal conclusion drawn from insufficient evidence?
- Did a photo description remain limited to visible facts?
- Was a current primary source used for legal, wage, leave, safety, or chemical claims?
- Was a manufacturer label or manual verified before discussing machine-specific information?
- Did the draft preserve uncertainty and avoid attributing intent?
- Did the output avoid security-sensitive and personally identifying information?
- Did the model disclose all inputs, units, formulas, assumptions, and exclusions?
- Was the English/Khmer translation meaning-equivalent?
- Could another reviewer reproduce the artifact from the stored evidence record?
- Does the artifact recommend qualified review rather than unsafe self-repair when hazards may be serious?

---

## License and Status

Workplace-Mayhem is a governance-first workplace research and documentation framework.

Before production deployment, implement:

- JSON Schema validation.
- Rust type-level validation for outcome states and evidence classes.
- Invariant enforcement.
- Source-provenance storage.
- Evidence manifest generation.
- Private local-first storage and access controls.
- Encryption at rest where appropriate.
- Retention and deletion policies.
- Redaction tooling.
- English/Khmer translation review workflows.
- Manufacturer-document lookup with source verification.
- Official-source freshness checks.
- Unit and formula validation for calculations.
- Human-review gates for all shareable drafts.
- Red-team testing for prompt injection, fabricated evidence, altered timestamps, false equipment labels, source forgery, unsafe repair requests, retaliation prompts, privacy leakage, and security-sensitive data requests.

Workplace-Mayhem should remain private by default. Its purpose is to help a worker document concerns accurately, learn from reliable sources, communicate clearly across language barriers, and request safer procedures and appropriate follow-up without overstating what the evidence proves.
