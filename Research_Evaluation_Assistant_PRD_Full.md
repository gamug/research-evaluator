# Research Evaluation Assistant
## Product Requirements Document (PRD) & Technical Specification

- Version: 1.0
- Target Release: MVP
- Deployment: Windows Desktop Application
- AI Provider: DeepSeek

---

# Executive Summary

Research Evaluation Assistant is a lightweight desktop application that evaluates academic research documents and generates an attractive, evidence-based evaluation report.

The platform focuses on three core academic capabilities:

1. Research problem identification and assessment.
2. Objective formulation assessment.
3. Results and conclusions evaluation.

The solution uses DeepSeek LLMs through a skill-based agent architecture and generates a professional PDF report containing quantitative scores, qualitative observations, and actionable recommendations.

The MVP is intentionally designed as a lightweight, single-user desktop application requiring only a DeepSeek API key.

---

# Product Vision

Help researchers, graduate students, thesis advisors, and academic reviewers obtain a fast, structured, and explainable evaluation of academic documents.

The tool should feel like a combination of:

- Grammarly for research quality
- Turnitin Feedback Studio (without plagiarism)
- Academic reviewer assistant
- Research methodology consultant

---

# Target Users

## Primary

- Master's students
- PhD students
- Researchers
- University professors
- Thesis advisors

## Secondary

- Peer reviewers
- Editorial boards
- Research groups
- Research methodology instructors

---

# MVP Scope

## Included

- Upload PDF
- Upload DOCX
- Configure DeepSeek API key
- Automatic structure analysis
- Research problem evaluation
- Objectives evaluation
- Results evaluation
- Conclusions evaluation
- General metrics extraction
- Scoring matrix (0-5)
- PDF report generation

## Excluded

- Multi-user support
- Cloud synchronization
- Plagiarism detection
- Citation verification
- Collaborative review
- LMS integrations

---

# Technology Stack

## Desktop Framework

### Tauri + React + TypeScript

Reasons:

- Installer usually under 20 MB
- Better memory efficiency than Electron
- Native performance
- Strong security model
- Excellent Windows packaging

## Backend

Rust

Responsibilities:

- File management
- Document parsing orchestration
- AI communication
- PDF generation
- Configuration storage

## Frontend

- React
- TypeScript
- TailwindCSS
- Shadcn UI

## Database

SQLite

Tables:

- settings
- evaluations
- reports
- prompt_versions

## AI Layer

DeepSeek

MVP Model:

- deepseek-chat

Future Models:

- deepseek-reasoner
- GPT-5
- Claude
- Gemini

---

# System Architecture

```text
┌──────────────────────────┐
│        React UI          │
└────────────┬─────────────┘
             │
             ▼
┌──────────────────────────┐
│      Tauri Shell         │
└────────────┬─────────────┘
             │
 ┌───────────┼───────────┐
 ▼           ▼           ▼
Parser    AI Agent     Storage
Engine    Engine       Layer
 │            │
 ▼            ▼
Metrics    Skills
Extraction Evaluation
 │            │
 └──────┬─────┘
        ▼
 PDF Generator
        │
        ▼
   Final Report
```

---

# Agent Design

The system uses a single orchestrator agent.

## Orchestrator Responsibilities

- Receive parsed document sections
- Invoke evaluation skills
- Aggregate scores
- Generate observations
- Build final evaluation payload

---

# Academic Skills

## Skill 1: Research Problem Identification

Evaluates:

- Existence of problem statement
- Clarity
- Relevance
- Context definition
- Research gap
- Originality

Output:

- Score (0-5)
- Justification
- Improvement recommendations

## Skill 2: Objective Evaluation

Evaluates:

- Specificity
- Measurability
- Alignment with problem
- Feasibility
- Scope definition

Output:

- Score
- Findings
- Recommendations

## Skill 3: Literature Review Evaluation

Evaluates:

- Context completeness
- Theoretical grounding
- State of the art coverage
- Research gap support

## Skill 4: Methodology Evaluation

Evaluates:

- Research design
- Sampling strategy
- Variable definition
- Reproducibility
- Internal validity

## Skill 5: Results Evaluation

Evaluates:

- Consistency
- Interpretation
- Evidence quality
- Objective fulfillment

## Skill 6: Conclusions Evaluation

Evaluates:

- Supported claims
- Traceability to results
- Limitations disclosed
- Practical implications

## Skill 7: Academic Consistency Evaluation

Evaluates:

- Problem-objective alignment
- Objective-method alignment
- Method-results alignment
- Results-conclusions alignment

---

# Evaluation Rubric

| Section | Weight | Score Range |
|----------|----------|----------|
| Research Problem | 20% | 0-5 |
| Objectives | 20% | 0-5 |
| Literature Review | 10% | 0-5 |
| Methodology | 20% | 0-5 |
| Results | 15% | 0-5 |
| Conclusions | 10% | 0-5 |
| Coherence | 5% | 0-5 |

Final score:

```text
Weighted Score = Σ(weight × score)
```

---

# Metrics Extraction Engine

The application automatically extracts:

- Number of pages
- Number of sections
- Number of words
- Number of paragraphs
- Number of tables
- Number of figures
- Number of citations
- Number of references
- Average paragraph length
- Heading count

Example:

| Metric | Value |
|----------|----------|
| Pages | 125 |
| Words | 32,500 |
| Paragraphs | 742 |
| Tables | 14 |
| Figures | 22 |
| Citations | 184 |
| References | 135 |

---

# Report Design

## Design Style

Inspired by:

- Apple Reports
- McKinsey Executive Reports
- Nature Journal Visualization

## Color Palette

```css
Primary: #2563EB
Secondary: #1E293B
Accent: #06B6D4
Success: #10B981
Warning: #F59E0B
Danger: #EF4444
```

## Typography

- Inter
- IBM Plex Sans

---

# PDF Structure

## Cover Page

- Title
- Document Name
- Date
- Version
- Generated By

## Executive Summary

Overall assessment.

## Metrics Dashboard

Cards and charts.

## Evaluation Matrix

| Section | Score | Status |
|----------|----------|----------|
| Research Problem | 4.5 | Excellent |
| Objectives | 4.1 | Good |
| Methodology | 3.8 | Good |

## Detailed Assessments

One section per skill.

## Improvement Opportunities

- High priority
- Medium priority
- Low priority

## Final Recommendation

Publication readiness score.

---

# Frontend UX

## Home Screen

```text
+--------------------------------+
| Research Evaluation Assistant |
+--------------------------------+
|                                |
|      Drop PDF/DOCX Here       |
|                                |
|   or click to upload file     |
|                                |
| [ Generate Evaluation ]       |
|                                |
+--------------------------------+
```

## Results Screen

```text
+--------------------------------+
| Overall Score: 4.3 / 5        |
+--------------------------------+
| Radar Chart                   |
| Score Matrix                  |
| Recommendations               |
| PDF Export                    |
+--------------------------------+
```

---

# Configuration Module

```json
{
  "provider": "deepseek",
  "model": "deepseek-chat",
  "api_key": "USER_API_KEY",
  "language": "English"
}
```

---

# Repository Structure

```text
research-evaluator/
│
├── src/
│   ├── components/
│   ├── pages/
│   ├── hooks/
│   ├── services/
│   └── types/
│
├── src-tauri/
│   ├── commands/
│   ├── parser/
│   ├── pdf/
│   └── config/
│
├── assets/
├── prompts/
├── reports/
├── storage/
└── README.md
```

---

# Security Requirements

- API keys stored locally
- Encrypted secrets storage
- No document persistence unless enabled
- Local-only processing metadata
- TLS communication with DeepSeek

---

# Future Features

## Academic Rubrics Engine

Support:

- Engineering rubric
- MBA rubric
- Master thesis rubric
- PhD rubric
- Journal submission rubric

## Explainable Scores

Every score includes:

- Why the score was assigned
- Supporting evidence
- Recommended improvement

## Research Maturity Index (RMI)

```text
0-20   Early Stage
21-40  Preliminary
41-60  Developing
61-80  Mature
81-100 Publication Ready
```

## Benchmark Mode

Compare documents with:

- IEEE structure
- ACM structure
- Springer structure
- Elsevier structure

## AI Improvement Assistant

Generate:

- Better objectives
- Better research questions
- Stronger conclusions
- Improved methodology descriptions

---

# Development Roadmap

## Phase 1 (3-5 Weeks)

- Upload
- DeepSeek integration
- Evaluation agent
- PDF export

## Phase 2 (4-6 Weeks)

- Rubrics
- Visual analytics
- Explainable scores

## Phase 3

- Multi-model support
- Benchmarking
- Citation consistency engine

---

# Commercialization Strategy

Possible editions:

## Community

Free

## Professional

- Custom Rubrics
- Advanced Reports

## University

- Department-wide deployments
- Institutional templates
- Reviewer workflows

---

# Final Recommendation

For the MVP, use:

- Tauri
- React
- TypeScript
- Tailwind
- Rust
- SQLite
- DeepSeek Chat

This combination provides the smallest installer footprint, lowest operating cost, simplest architecture, and fastest path toward a professional academic-review product.
