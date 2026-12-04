# Event Storming: pull-request-actions

## Scope of this canvas

Two mutation chains share the existing observation cycle:

- **Merge:** the developer selects a watched pull request, confirms a merge
  strategy and the head commit, the Watched Pull Request aggregate applies the
  approval, head, and pending gates, and GitHub returns merged, enqueued,
  pending, or failed.
- **Branch update:** the developer selects a watched pull request that is
  behind its base, confirms the update method and the head commit, the same
  aggregate applies the branch, head, and pending gates, and GitHub updates the
  branch or fails.

The canvas reuses the declared Watched Pull Request and Activity Record
aggregates. A merge or branch update request is a pending action record inside
the Watched Pull Request aggregate, not a new aggregate. The confirmation, the
approval gate, the acting account, the merge strategy set, and the stacked
merge behavior are policies; all seven behavior questions are closed. Q1 and
Q3-Q7 govern the merge; Q2 governs the branch update.

Decisions applied: Frame confirmed 2026-12-04; nine terms confirmed 2026-12-04;
personas reuse-only.

## Event chain

| # | Event | Emitted by | Trigger: actor → command | Policy reaction | Read model |
|---|---|---|---|---|---|
| 1 | Merge refused | Merge gate policy (Watched Pull Request aggregate) | Developer → Merge Pull Request | The merge gate refuses when the review decision is not approved or the merge state is not clean, the confirmed head differs from the observed head, a pending action exists, or the pull request is not open. No GitHub request. | Action result, Inbox |
| 2 | Merge requested | Watched Pull Request (aggregate) | Developer → Merge Pull Request | Record the pending action; the acting account policy selects a writer (Q3 closed); the GitHub merge policy sends squash or rebase, filtered by the repository's allowed methods (Q4 closed), and uses the stack path (Q6 closed: the whole downstack is included). | Inbox, Pull request detail |
| 3 | Merge completed | GitHub | GitHub merge policy → merge request | Record merged; clear the pending action; refresh the view. | Action result, Inbox |
| 4 | Merge enqueued | GitHub | GitHub merge policy → merge request | Record enqueued; clear the pending action; refresh the view. The pull request remains open in the merge queue. | Action result, Inbox |
| 5 | Merge pending | GitHub | GitHub merge policy → merge request | Record pending; poll the asynchronous result until it completes or fails. | Action result, Inbox |
| 6 | Merge failed | GitHub | GitHub merge policy → merge request, or async result poll | Record the failure reason; clear the pending action; refresh the view. | Action result, Inbox |
| 7 | Branch update refused | Branch gate policy (Watched Pull Request aggregate) | Developer → Update Pull Request Branch | The branch gate refuses when the merge state is not behind, the confirmed head differs from the observed head, a pending action exists, or the pull request is not open. No GitHub request. | Action result, Inbox |
| 8 | Branch update requested | Watched Pull Request (aggregate) | Developer → Update Pull Request Branch | Record the pending action; the acting account policy selects a writer (Q3 closed); the GitHub branch update policy sends the request. | Inbox, Pull request detail |
| 9 | Branch updated | GitHub | GitHub branch update policy → branch update request | Record success; clear the pending action; refresh the view. The head changed. | Action result, Inbox |
| 10 | Branch update failed | GitHub | GitHub branch update policy → branch update request | Record the failure reason; clear the pending action; refresh the view. | Action result, Inbox |
| 11 | Pending action cleared | Result policy or pending cleanup (Watched Pull Request aggregate) | A merge or branch result, or a terminal observation | Remove the pending action; the next action is allowed. | Inbox, Pull request detail |
| 12 | Pull request observed | Watched Pull Request (aggregate) | Check cycle → Observe pull request | Update the state, head, review decision, and merge state; classify activity. A branch update head change is not activity (R10). | Inbox, Activity history |
| 13 | Activity recorded | Activity policy (Watched Pull Request aggregate) | Pull request observed | Append one activity record; the own-action policy records the merge read when passuff requested it (Q7 closed). | Activity history, Inbox |
| 14 | Notification produced | Notification policy (Watched Pull Request aggregate) | Activity recorded | Group and deliver the notification unless the merge was requested through the inbox (Q7 closed). | Notification report |

## Reverse narrative

**Why is a notification produced?**
Because activity was recorded after the check cycle observed a merged pull
request, which required GitHub to complete a merge, which required the developer
to confirm a merge command at head `1a2b3c`, which required the approval gate and
the pending-action gate to pass on a watched pull request the developer saw in
the inbox.

**Why was the merge refused?**
Because the review decision was not approved, the confirmed head no longer
matched the observed head, a pending action was already open, or the pull
request was no longer open. The aggregate refused before any GitHub request.

**Why was the branch updated?**
Because the merge state was behind, the confirmed head matched, and no pending
action existed. The developer confirmed the update, the acting account held
write permission, and GitHub replayed the branch onto its base.

**Why is a pending action cleared?**
Because GitHub returned merged, enqueued, or failed, or the next observation
showed a terminal state. The pending action exists only while the result is
unknown.

## Canvas

The legend applies to the three focused diagrams below. The union of the three
diagrams names every event, command, aggregate, actor, policy, read model,
record, configuration, and report in the event chain.

### Legend

```mermaid
flowchart LR
    subgraph legend["Legend"]
        legendActor(["Actor"])
        legendCommand[["Command"]]
        legendEvent("Event")
        legendAggregate{{"Aggregate"}}
        legendConfig[/"Configuration"/]
        legendRecord[("Record")]
        legendPolicy{"Policy"}
        legendRead[["Read model"]]
        legendReport[/"Report"/]
        legendExternal["External system"]
    end

    classDef actor fill:#f3f4f6,stroke:#374151,stroke-width:2px,color:#111827;
    classDef command fill:#dbeafe,stroke:#1e40af,stroke-width:2px,color:#172554;
    classDef event fill:#ffedd5,stroke:#c2410c,stroke-width:2px,color:#7c2d12;
    classDef aggregate fill:#e9d5ff,stroke:#6b21a8,stroke-width:3px,color:#3b0764;
    classDef config fill:#fef9c3,stroke:#a16207,stroke-width:2px,color:#713f12;
    classDef record fill:#ecfdf5,stroke:#047857,stroke-width:2px,color:#064e3b;
    classDef policy fill:#fce7f3,stroke:#9d174d,stroke-width:2px,color:#831843;
    classDef readmodel fill:#f0fdf4,stroke:#166534,stroke-width:2px,color:#14532d;
    classDef reportkind fill:#fff7ed,stroke:#9a3412,stroke-width:2px,color:#7c2d12;
    classDef external fill:#f3f4f6,stroke:#374151,stroke-width:2px,stroke-dasharray:6 4,color:#111827;

    class legendActor actor;
    class legendCommand command;
    class legendEvent event;
    class legendAggregate aggregate;
    class legendConfig config;
    class legendRecord record;
    class legendPolicy policy;
    class legendRead readmodel;
    class legendReport reportkind;
    class legendExternal external;
```

### Merge chain

```mermaid
flowchart LR
    dev(["Developer"])
    readInbox[["Inbox<br/>read model"]]
    readDetail[["Pull request detail<br/>review decision, merge state, head"]]
    readConfirm[["Action confirmation<br/>account, strategy, confirmed head"]]
    readResult[["Action result<br/>merged, enqueued, pending, refused, failed"]]
    policyConfirm{"Confirmation policy<br/>PR, action, account, strategy, head"}
    cmdMerge[["Merge Pull Request<br/>strategy + confirmed head"]]
    policyMergeGate{"Merge gate<br/>approved and clean, head, pending"}
    aggPR{{"Watched Pull Request<br/>aggregate"}}
    pending[("Pending action<br/>record")]
    result[("Merge result<br/>record")]
    evMergeRefused("Merge refused")
    evMergeRequested("Merge requested")
    policyActing{"Acting account policy<br/>choose a writer, preselect watcher"}
    policyGitHubMerge{"GitHub merge policy<br/>squash or rebase, allowed<br/>async for stacks"}
    policyPoll{"Async result poll"}
    gh["GitHub<br/>external system"]
    evMergeCompleted("Merge completed")
    evMergeEnqueued("Merge enqueued")
    evMergePending("Merge pending")
    evMergeFailed("Merge failed")
    policyResult{"Result policy<br/>record and clear pending"}
    evPendingCleared("Pending action cleared")

    dev -->|selects and confirms| policyConfirm
    readInbox -.-> dev
    readInbox --> readDetail
    readDetail --> readConfirm
    policyConfirm --> cmdMerge
    policyConfirm -.-> readConfirm
    cmdMerge --> policyMergeGate
    policyMergeGate -->|passes| aggPR
    policyMergeGate -->|refuses| evMergeRefused
    aggPR --> evMergeRequested
    aggPR --> pending
    evMergeRequested --> policyActing
    policyActing --> policyGitHubMerge
    policyGitHubMerge -->|merge request| gh
    gh -->|merged| evMergeCompleted
    gh -->|enqueued| evMergeEnqueued
    gh -->|pending| evMergePending
    gh -->|failed| evMergeFailed
    evMergePending --> policyPoll
    policyPoll -->|poll| gh
    evMergeCompleted --> policyResult
    evMergeEnqueued --> policyResult
    evMergePending --> policyResult
    evMergeFailed --> policyResult
    policyResult --> aggPR
    policyResult --> result
    policyResult --> evPendingCleared
    evPendingCleared --> pending
    evMergeRefused -.-> readResult
    evMergeCompleted -.-> readResult
    evMergeEnqueued -.-> readResult
    evMergePending -.-> readResult
    evMergeFailed -.-> readResult
    aggPR -.-> readInbox
    aggPR -.-> readDetail

    classDef actor fill:#f3f4f6,stroke:#374151,stroke-width:2px,color:#111827;
    classDef command fill:#dbeafe,stroke:#1e40af,stroke-width:2px,color:#172554;
    classDef event fill:#ffedd5,stroke:#c2410c,stroke-width:2px,color:#7c2d12;
    classDef aggregate fill:#e9d5ff,stroke:#6b21a8,stroke-width:3px,color:#3b0764;
    classDef record fill:#ecfdf5,stroke:#047857,stroke-width:2px,color:#064e3b;
    classDef policy fill:#fce7f3,stroke:#9d174d,stroke-width:2px,color:#831843;
    classDef readmodel fill:#f0fdf4,stroke:#166534,stroke-width:2px,color:#14532d;
    classDef external fill:#f3f4f6,stroke:#374151,stroke-width:2px,stroke-dasharray:6 4,color:#111827;

    class dev actor;
    class cmdMerge command;
    class evMergeRefused,evMergeRequested,evMergeCompleted,evMergeEnqueued,evMergePending,evMergeFailed,evPendingCleared event;
    class aggPR aggregate;
    class pending,result record;
    class policyConfirm,policyMergeGate,policyActing,policyGitHubMerge,policyPoll,policyResult policy;
    class readInbox,readDetail,readConfirm,readResult readmodel;
    class gh external;
```

### Branch update chain

```mermaid
flowchart LR
    dev(["Developer"])
    readInbox[["Inbox<br/>read model"]]
    readDetail[["Pull request detail<br/>merge state, head"]]
    readConfirm[["Action confirmation<br/>account, method, confirmed head"]]
    readResult[["Action result<br/>updated, refused, failed"]]
    policyConfirm{"Confirmation policy<br/>PR, action, account, method, head"}
    cmdBranch[["Update Pull Request Branch<br/>method + confirmed head"]]
    policyBranchGate{"Branch gate<br/>behind, head, pending"}
    aggPR{{"Watched Pull Request<br/>aggregate"}}
    pending[("Pending action<br/>record")]
    evBranchRefused("Branch update refused")
    evBranchRequested("Branch update requested")
    policyActing{"Acting account policy<br/>choose a writer, preselect watcher"}
    policyGitHubBranch{"GitHub branch update policy"}
    gh["GitHub<br/>external system"]
    evBranchUpdated("Branch updated")
    evBranchFailed("Branch update failed")
    policyResult{"Result policy<br/>record and clear pending"}
    evPendingCleared("Pending action cleared")

    dev -->|selects and confirms| policyConfirm
    readInbox -.-> dev
    readInbox --> readDetail
    readDetail --> readConfirm
    policyConfirm --> cmdBranch
    policyConfirm -.-> readConfirm
    cmdBranch --> policyBranchGate
    policyBranchGate -->|passes| aggPR
    policyBranchGate -->|refuses| evBranchRefused
    aggPR --> evBranchRequested
    aggPR --> pending
    evBranchRequested --> policyActing
    policyActing --> policyGitHubBranch
    policyGitHubBranch -->|branch update| gh
    gh -->|updated| evBranchUpdated
    gh -->|failed| evBranchFailed
    evBranchUpdated --> policyResult
    evBranchFailed --> policyResult
    policyResult --> aggPR
    policyResult --> evPendingCleared
    evPendingCleared --> pending
    evBranchRefused -.-> readResult
    evBranchUpdated -.-> readResult
    evBranchFailed -.-> readResult
    aggPR -.-> readInbox
    aggPR -.-> readDetail

    classDef actor fill:#f3f4f6,stroke:#374151,stroke-width:2px,color:#111827;
    classDef command fill:#dbeafe,stroke:#1e40af,stroke-width:2px,color:#172554;
    classDef event fill:#ffedd5,stroke:#c2410c,stroke-width:2px,color:#7c2d12;
    classDef aggregate fill:#e9d5ff,stroke:#6b21a8,stroke-width:3px,color:#3b0764;
    classDef record fill:#ecfdf5,stroke:#047857,stroke-width:2px,color:#064e3b;
    classDef policy fill:#fce7f3,stroke:#9d174d,stroke-width:2px,color:#831843;
    classDef readmodel fill:#f0fdf4,stroke:#166534,stroke-width:2px,color:#14532d;
    classDef external fill:#f3f4f6,stroke:#374151,stroke-width:2px,stroke-dasharray:6 4,color:#111827;

    class dev actor;
    class cmdBranch command;
    class evBranchRefused,evBranchRequested,evBranchUpdated,evBranchFailed,evPendingCleared event;
    class aggPR aggregate;
    class pending record;
    class policyConfirm,policyBranchGate,policyActing,policyGitHubBranch,policyResult policy;
    class readInbox,readDetail,readConfirm,readResult readmodel;
    class gh external;
```

### Observation and activity

```mermaid
flowchart LR
    policyCycle{"Check cycle"}
    cmdObserve[["Observe pull request"]]
    gh["GitHub<br/>external system"]
    aggPR{{"Watched Pull Request<br/>aggregate"}}
    pending[("Pending action<br/>record")]
    evObserved("Pull request observed")
    policyActivity{"Activity policy"}
    evActivity("Activity recorded")
    aggActivity{{"Activity Record<br/>aggregate"}}
    readInbox[["Inbox<br/>read model"]]
    readActivity[["Activity history<br/>read model"]]
    policyCleanup{"Pending cleanup<br/>result or terminal observation"}
    evPendingCleared("Pending action cleared")
    policyNotify{"Notification policy<br/>own merge recorded read"}
    evNotification("Notification produced")
    report[/"Notification report"/]
    scope[/"Watch scope<br/>configuration"/]
    focus[/"Focus<br/>configuration"/]

    policyCycle --> cmdObserve
    gh -->|state, head, review decision, merge state| cmdObserve
    cmdObserve --> aggPR
    aggPR --> evObserved
    evObserved --> policyActivity
    policyActivity --> evActivity
    evActivity --> aggActivity
    aggActivity --> readInbox
    aggActivity --> readActivity
    evObserved -.-> readInbox
    evObserved --> policyCleanup
    policyCleanup --> evPendingCleared
    evPendingCleared --> pending
    scope -.-> readInbox
    focus -.-> readInbox
    evActivity --> policyNotify
    policyNotify --> evNotification
    evNotification --> report
    policyNotify -.->|suppresses own merge| report

    classDef command fill:#dbeafe,stroke:#1e40af,stroke-width:2px,color:#172554;
    classDef event fill:#ffedd5,stroke:#c2410c,stroke-width:2px,color:#7c2d12;
    classDef aggregate fill:#e9d5ff,stroke:#6b21a8,stroke-width:3px,color:#3b0764;
    classDef config fill:#fef9c3,stroke:#a16207,stroke-width:2px,color:#713f12;
    classDef record fill:#ecfdf5,stroke:#047857,stroke-width:2px,color:#064e3b;
    classDef policy fill:#fce7f3,stroke:#9d174d,stroke-width:2px,color:#831843;
    classDef readmodel fill:#f0fdf4,stroke:#166534,stroke-width:2px,color:#14532d;
    classDef reportkind fill:#fff7ed,stroke:#9a3412,stroke-width:2px,color:#7c2d12;
    classDef external fill:#f3f4f6,stroke:#374151,stroke-width:2px,stroke-dasharray:6 4,color:#111827;

    class cmdObserve command;
    class evObserved,evActivity,evNotification,evPendingCleared event;
    class aggPR,aggActivity aggregate;
    class scope,focus config;
    class pending record;
    class policyCycle,policyActivity,policyCleanup,policyNotify policy;
    class readInbox,readActivity readmodel;
    class report reportkind;
    class gh external;
```

## Elements and kinds

| Kind | Elements |
|---|---|
| Actor | Developer |
| External system | GitHub, merge queue (GitHub mechanism) |
| Commands | Merge Pull Request, Update Pull Request Branch, Observe pull request |
| Events | Merge refused, Merge requested, Merge completed, Merge enqueued, Merge pending, Merge failed, Branch update refused, Branch update requested, Branch updated, Branch update failed, Pending action cleared, Pull request observed, Activity recorded, Notification produced |
| Aggregates | Watched Pull Request (state, head, review decision, merge state, pending action, merge result, stack membership; one pending action at a time), Activity Record (stable id, observation time, read flag; history bounded to 500) |
| Configuration | Watch scope, Focus |
| Records | Pending action (one per watched pull request), Merge result (last merge outcome) |
| Policies | Confirmation, Merge gate, Branch gate, Acting account, GitHub merge, GitHub branch update, Async result poll, Result, Pending cleanup, Check cycle, Activity, Notification |
| Read models | Inbox, Pull request detail, Action confirmation, Action result, Activity history |
| Reports | Notification |

No record, configuration, external fact, or report is drawn as an aggregate:

- **Pending action** is a record inside the Watched Pull Request aggregate. It is
  not a separate aggregate: one merge or branch update may be outstanding per
  watched pull request.
- **Merge result** is a record on the Watched Pull Request, not an aggregate.
- **Merge queue** is a GitHub mechanism, not a passuff aggregate.
- **Watch scope** and **Focus** are configuration; they filter which watched
  pull requests are visible and actionable.
- **Action confirmation** and **Action result** are read models.
- **Notification** is a grouped report, not an aggregate.

## Model consequences for the existing implementation

- `WatchedPullRequest` gains the observed `review_decision` and `merge_state`,
  plus a `pending_action` record and the last merge result. The state schema
  version changes and needs a migration.
- `PullRequestView` gains the acting account label, `node_id`, review decision,
  merge state, pending action, and merge result. `InboxView` currently flattens
  pull requests across accounts; the acting account must be identified (Q3).
- `NODES_QUERY` adds `reviewDecision`, `mergeable`, and `mergeStateStatus`, and
  the repository's allowed merge methods (Q4). The repository settings need a
  fallback when GitHub omits them.
- `GitHubApiAdapter` is a GraphQL-only client. The asynchronous merge endpoint is
  REST and is required for stacked pull requests (Q6); branch updates and
  non-stack merges can use GraphQL mutations. A REST client and its error
  mapping are new.
- `TuiAction` gains merge and branch update requests, a confirmation view, and a
  result view. `apply_action` needs asynchronous GitHub calls and credential
  resolution; it currently only reads the inbox and opens URLs.
- The acting account policy selects one credential per action. A token without
  write permission must leave the action unavailable with a reported reason,
  not fail silently (Q3).
- The own-action rule is unchanged for comments and reviews. A merge requested
  through the inbox is recorded read and does not notify; a merge performed
  outside passuff still notifies (Q7 closed).
- The acceptance fake GitHub must answer the merge, merge-async, async result,
  and update-branch routes; the existing fake only answers GraphQL.
- The read-only posture in `docs/arc42/02`, `docs/arc42/03`, and
  `docs/domain-model.md` changes with this capability.

## Open questions

- All seven behavior questions are closed. The resolutions are in
  `questions.md`; the merge uses Q1 and Q3-Q7, and the branch update uses Q2,
  Q3, and Q5.

## Phase review (Event Storming)

- Rendered the legend and three focused diagrams with `mermaid-cli` (Chromium
  with `--no-sandbox`) at 1600 px width; labels are legible and the four images
  render without errors.
- Every event, command, aggregate, actor, policy, read model, record,
  configuration, and report in the event chain appears in the legend or one of
  the three focused diagrams.
- Cause and effect are symmetric: merge requested/refused, merge completed,
  enqueued, pending, failed; branch update requested/refused, updated, failed;
  pending action cleared after every result; observation, activity, and
  notification.
- Every aggregate is a declared consistency boundary: Watched Pull Request and
  Activity Record. Pending action and Merge result are records; Merge queue is a
  GitHub mechanism; Watch scope and Focus are configuration.
- The lines and the pictures name the same aggregates and commands.
- All nine confirmed terms record a collision check. All seven behavior
  questions are closed.
- Correction during review: the first single-canvas render was illegible at
  784x550, so the canvas is a legend and three focused diagrams.
