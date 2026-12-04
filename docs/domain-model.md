# Domain Model

## Scope and modeling status

The model covers Pull Request Watching, the domain in which a developer
configures GitHub accounts and receives notifications about activity on the pull
requests those accounts authored.

Excluded: code review of diffs, GitHub mutations other than the confirmed
merge or branch update (commenting, approving, closing, editing), delivery
channels other than the local desktop surface, and organization-level policy.

This model covers the implemented watch, status, activity-review, stack-review,
watch-scope, confirmed-merge, and confirmed-branch-update capabilities through
the two pull-request-action changes. The core is UI-agnostic: a notification is a
grouped report, and a UI adapter delivers it. Delivery is an external
relationship, not part of the Notification value. An account's credential mode
and expected login are configuration and validation attributes, not separate
domain entities; the account remains the identity that owns authored pull
requests. An activity record is a retained fact about a watched pull request;
the inbox is a read model over records and watched pull requests, not a second
aggregate. The watch scope is configuration that filters which pull requests
enter the model.

Account failure is a report condition, not a domain entity. Event-family
settings are configuration, not domain structure; both are defined in the
glossary and design. Observation targets and the reconciliation pass are
transient selections over the existing aggregates, not new entities: the
Watched Pull Request aggregate keeps its baseline and observations, and a
terminal watched pull request remains recorded while leaving the observation
target set.

## Diagram notation and legend

This is notation only, not part of the domain model. Containment shows
bounded-context membership. Read a labeled arrow from source to target; it is
not a runtime call. Shape, border, and labels carry meaning independently of
color.

```mermaid
---
config:
  layout: elk
  elk:
    mergeEdges: false
---
flowchart TB
    subgraph legendContext["Bounded context (BC)"]
        legendAggregate{{"Aggregate<br/>Collapsed consistency boundary"}}
    end
    legendExternal["External system"]
    legendAggregate -->|domain relationship| legendExternal

    classDef aggregateStyle fill:#dbeafe,stroke:#1e40af,stroke-width:3px,color:#172554;
    classDef externalStyle fill:#f3f4f6,stroke:#374151,stroke-width:2px,stroke-dasharray:6 4,color:#111827;
    class legendAggregate aggregateStyle;
    class legendExternal externalStyle;
    style legendContext fill:#f0fdf4,stroke:#166534,stroke-width:2px,rx:24,ry:24,color:#14532d
```

## Structural overview

```mermaid
---
config:
  layout: elk
  elk:
    mergeEdges: false
  flowchart:
    nodeSpacing: 45
    rankSpacing: 80
---
flowchart TB
    subgraph context["Pull Request Watching (BC)"]
        account["Account<br/>GitHub identity"]
        authored["Authored Pull Request<br/>repository and number"]
        watched{{"Watched Pull Request<br/>Aggregate"}}
        state["Watcher State<br/>durable observations"]
        activity["Activity Record<br/>retained event"]
        notification["Notification<br/>grouped report"]
    end

    developer["Developer"]
    github["GitHub"]
    desktop["Desktop notification surface"]
    audio["Audio player"]

    developer -->|configures| account
    account -->|authors| authored
    developer -->|confirms a merge or branch update on| watched
    authored -->|observed as| watched
    watched -->|part of| state
    watched -->|recorded as| activity
    activity -->|part of| state
    watched -->|produces| notification
    authored -->|short-lived state change| notification
    github -->|reports activity on| authored
    github -->|reports the merge or branch update result on| watched
    watched -->|requests a merge or branch update through the acting account| github
    notification -->|delivered by a UI adapter through| desktop
    notification -->|may request| audio

    classDef aggregateStyle fill:#dbeafe,stroke:#1e40af,stroke-width:3px,color:#172554;
    classDef externalStyle fill:#f3f4f6,stroke:#374151,stroke-width:2px,stroke-dasharray:6 4,color:#111827;
    classDef entityStyle fill:#ecfdf5,stroke:#047857,stroke-width:2px,color:#064e3b;
    class watched aggregateStyle;
    class account,authored,state,notification entityStyle;
    class developer,github,desktop,audio externalStyle;
    style context fill:#f0fdf4,stroke:#166534,stroke-width:2px,rx:24,ry:24,color:#14532d
```

## Boundaries and responsibilities

| Bounded context | Responsibility | Explicitly outside its responsibility |
|---|---|---|
| Pull Request Watching | Observe authored pull requests, classify eligible activity, deduplicate it, and produce one grouped notification per pull request per check cycle. | Changing GitHub state, reviewing code, and delivering notifications beyond the local desktop surface. |
| Pull Request Action | Validate and execute the confirmed merge or branch update on a watched pull request, record the pending action and result, and mark the own merge read. | Approving, commenting, closing, editing, local git operations, and admin bypass. |
| Activity Review | Retain activity records and expose the watch status and inbox read model with read state. | Changing GitHub state, delivery, and configuration editing. |
| Watch Configuration | Edit the global repository scope atomically and expose the terminal picker. | Per-account scope, a full repository catalog, and changing GitHub state. |

| Aggregate | Owning context | Consistency responsibility |
|---|---|---|
| Watched Pull Request | Pull Request Watching | Holds the baseline, the seen activity identities, the last CI result, the pull request state, the review decision, the merge state, the allowed merge strategies, the pending action, the merge result, the branch update result, the own-merge marker, and the GitHub-reported stack membership for one authored pull request. Guarantees that an activity event is reported at most once and that at most one action is pending. A short-lived pull request first seen after the first cycle is recorded as a Watched Pull Request with its state-change report already marked. |
| Activity Record | Activity Review | Retains one activity event with a stable id, observation time, pull request key, and read flag. The history is bounded to 500 records. |

## Relationships

| Relationship | Domain meaning | Governing contract or specification |
|---|---|---|
| Developer → Account | The developer configures one or more GitHub identities. | `watch-pull-requests` use case, R1 |
| Account → Authored Pull Request | An account authors zero or more pull requests; only authored pull requests enter the domain. | `watch-pull-requests` use case, R2 |
| Authored Pull Request → Watched Pull Request | Each observed authored pull request has one observation record with a baseline. A short-lived closed pull request first seen after the first cycle is recorded with its state-change report marked. | `watch-pull-requests` use case, R14, R26, R27 |
| Watched Pull Request → Notification | A watched pull request produces zero or one grouped notification per check cycle. | `watch-pull-requests` use case, R13 |
| Notification → Desktop notification surface | A UI adapter displays the grouped report as a local desktop message. | `watch-pull-requests` use case, Success guarantee |
| Notification → Audio player | A UI adapter may request one sound when sound is enabled. | `watch-pull-requests` use case, R24 |
| GitHub → Authored Pull Request | GitHub is the source of comments, reviews, CI results, and pull request state. | `watch-pull-requests` use case, R3–R8 |
| GitHub → Watched Pull Request (stack membership) | GitHub reports the stack number, size, position, and base; the watched pull request records them read-only. | `review-pull-request-stacks` use case, R1–R4 |
| Watched Pull Request → Activity Record | Each retained event becomes one activity record with a read flag. | `review-activity-inbox` use case, R5 |
| Activity Record → Inbox | The read model lists records newest first and counts unread. | `review-activity-inbox` use case, R1–R4 |
| Inbox → Terminal UI | A UI adapter renders the read model and marks records read. | `review-activity-inbox` use case, T1–T7 |
| Developer → Watch scope | The developer selects or deselects repositories and switches all/selected mode. | `change-watch-scope` use case, R1–R11 |
| Watch scope → Watched Pull Request / Inbox / Watch status | The scope filters observation and the visible records; excluded records are hidden and retained. | `change-watch-scope` use case, R2, R9 |
| Terminal UI → Watch scope | The picker edits the scope through `ScopeEditor`; it is a configuration-edit role separate from the read model. | `change-watch-scope` use case, Main flow |
| Watched Pull Request → Watch status | Status lists watched pull requests with state and CI. | `inspect-watch-status` use case, S3 |
| Developer → Watched Pull Request (merge) | The developer confirms a merge with an acting account, strategy, and confirmed head; the acting account performs it; GitHub reports merged, enqueued, pending, failed, or refused. | `merge-pull-request` use case, R1-R11 |
| Watched Pull Request → GitHub (merge) | A confirmed merge is sent through the acting account's write permission; a stack includes every open downstack member. | `merge-pull-request` use case, R3, R7 |
| Watched Pull Request → Inbox (merge state) | The review decision, merge state, allowed strategies, acting accounts, pending action, and result are read-model fields. | `merge-pull-request` use case, R1-R8 |
| Developer → Watched Pull Request (branch update) | The developer confirms a branch update with an acting account, method, and confirmed head; the acting account performs it; GitHub reports updated or failed. | `update-pull-request-branch` use case, R1-R11 |
| Watched Pull Request → GitHub (branch update) | A confirmed branch update is sent through the acting account's write permission by rebasing onto the base or merging the base into the branch. | `update-pull-request-branch` use case, R2, R3 |
| Watched Pull Request → Inbox (branch update state) | The pending action and branch update result are read-model fields; a head change is not activity. | `update-pull-request-branch` use case, R5, R6, R8 |

## Open modeling questions

None. Pull request stack is a GitHub-reported value on the Watched Pull Request,
and the watch scope is configuration, not an aggregate. The Terminal UI has a
read-model role, a configuration-edit role, and a confirmed-action role; the
last is Pull Request Action, not Activity Review. The branch update is part of
that action context; the pending action and result are records, not aggregates.
The model is complete for the approved capabilities.
Implementation may refine internal component names without changing these
domain relationships.
