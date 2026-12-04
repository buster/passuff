# 5. Building Block View

## Level 1 — System overview

```mermaid
flowchart TB
    subgraph configBoundary["passuff-config (library)"]
        Config["ConfigLoader"]
    end

    subgraph coreBoundary["passuff-core (library)"]
        Core["PassuffCore"]
        Classifier["ActivityClassifier"]
        GitHubPort["GitHubGateway port"]
        GitHubAdapter["GitHubApiAdapter"]
        StatePort["SnapshotStore port"]
        JsonStore["JsonStateStore"]
        CredentialPort["CredentialSource port"]
        Credential["SystemCredentialSource"]
        Inbox["Inbox / InboxService"]
        ActionPort["PullRequestActions port"]
        Action["ActionService"]
        WritePort["GitHubWriteGateway port"]
    end

    subgraph cliBoundary["passuff (binary)"]
        CLI["CLI"]
        InboxCli["InboxCli"]
        Renderer["TranscriptRenderer"]
        Delivery["DesktopDelivery"]
        Record["RecordingDelivery"]
        Sound["SystemSoundPlayer"]
    end

    subgraph tuiBoundary["passuff-tui (binary)"]
        TUI["TUI"]
    end

    CLI -->|load AppConfig| Config
    CLI -->|open, refresh| Core
    CLI --> InboxCli
    InboxCli --> Renderer
    InboxCli --> Inbox
    Inbox --> StatePort
    CLI --> Delivery
    CLI --> Record
    Delivery --> Sound
    Core --> Classifier
    Core --> GitHubPort
    GitHubPort --> GitHubAdapter
    Core --> StatePort
    StatePort --> JsonStore
    Core --> CredentialPort
    CredentialPort --> Credential
    TUI -->|InboxService| Core
    TUI -->|PullRequestActions| ActionPort
    ActionPort --> Action
    Action --> WritePort
    WritePort --> GitHubAdapter
    TUI -->|LiveObservation| Session
    Session --> Core
```

| Building block | Responsibility |
|---|---|
| `passuff-config` | Shared TOML schema, validation, `AppConfig`, `CoreConfig`, and `NotificationsConfig`. No UI or terminal dependency. |
| `passuff-core` | UI-agnostic observation, classification, credential resolution, state, `InboxService`, and the `RefreshReport` contract. |
| `PassuffCore` | Expose `with_ports`, `probe`, `refresh_targeted`, and `refresh_reconciliation`; compare a cheap change probe with the last successful cycle, select changed, new, transitioned, and short-lived targets, run the selected pass over all accounts, validate expected logins, and return notifications, account failures, and baselines. |
| `ActivityClassifier` | Pure classification of comments, reviews, review comments, CI transitions, state transitions, short-lived PRs, and reopen resets. |
| `GitHubGateway` / `GitHubApiAdapter` | Port and GraphQL adapter for the cheap change probe, the observation of selected node ids, and the assigned/review-requested discovery search, including GitHub-reported stack membership and the GraphQL allowance. |
| `PullRequestActions` / `ActionService` | Validate a confirmed merge against the observed review decision, merge state, strategy, acting account, confirmed head, and pending action; validate a confirmed branch update against the open state, behind merge state, acting account, confirmed head, and pending action; record the pending action and the result; the merge also records the own-merge marker. |
| `GitHubWriteGateway` | Merge a standalone pull request through the GraphQL mutation or a stacked pull request through the asynchronous REST merge endpoint; send the synchronous branch update mutation with the confirmed head and the chosen method; map the result. |
| `PullRequestStack` | Value object carrying the stack number, size, position, and ultimate base on a watched pull request; absent means standalone. |
| `WatchMode` / `WatchConfig` | Explicit all/selected scope; an empty selected set observes none. |
| `ScopeEditor` | Edit the watch scope atomically and preserve unrelated configuration; the watcher derives catch-up from the previous scope and retained records. |
| `ScopePicker` | Terminal screen for the scope mode, known repositories, manual entry, and errors. |
| `SetupSession` | Line-based first-run prompts, validation, and atomic configuration creation; never stores a token. |
| `SnapshotStore` / `JsonStateStore` | Port and versioned JSON persistence with atomic replacement and corruption recovery. |
| `CredentialSource` / `SystemCredentialSource` | Port and environment/command/file/gh credential resolution; tokens never persisted. |
| `passuff` | First adapter: parse arguments, load config, loop, render the transcript, deliver desktop notifications and sound, handle signals and exit codes. Its `CliRuntime` is also the non-e2e Gherkin harness's entry point. |
| `InboxService` / `Inbox` | Build the status and activity read model over the state store and mark activity read. |
| `InboxCli` | Render `status`, `inbox`, and `read` from `InboxService`; no GitHub calls. |
| `TuiApp` / `passuff-tui` | Render the inbox with ratatui, group stack members by repository and stack number and order them by position, cycle focus between watched PRs and activity, scroll the watched table, apply observation updates pushed by `ObservationSession`, open the scope picker, show an activity detail overlay, return an open intent for the pull request URL, open and confirm the merge and branch update actions, show the result, handle keys, and mark records read; a blocking input thread feeds keys, and `--snapshot` prints one frame. |
| `SystemBrowserOpener` | Launch the platform browser with a pull request URL; report a missing or failing opener as a status line. |
| `ObservationSession` | Decide when to probe, when to run a targeted pass, and when the reconciliation interval has elapsed; deliver the cycle's notifications, keep the last view on failure, and hand updates to the terminal loop. |
| `TranscriptRenderer` | Render notifications, the per-pass digest, status, inbox, account failures, fresh baselines, and empty cycles as terminal text. |
| `DesktopDelivery` | Real `notify-rust` delivery of one digest per check pass; production path on Linux E2E and macOS. |
| `RecordingDelivery` | Diagnostic and macOS E2E test double. Not a production component. |

## Level 2 — Key building blocks

### PassuffCore

**Responsibility:** Run one check cycle and return a `RefreshReport` without
depending on any UI or delivery adapter.

**Contained elements:**

| Element | Responsibility |
|---|---|
| Target selection | Diff the accepted and pending probes; select changed open, new open, transitions, short-lived, and discovery targets. |
| Account cycle | Resolve the login and credential, observe the selected targets, classify, and merge the observations into the account's records. |
| Account isolation | Convert an account failure into a reported failure while other accounts continue. |
| Baseline rule | Record a baseline on the first observation of every pull request. |
| Grouping | Create at most one notification per pull request per cycle. |
| Persistence ordering | Write state before returning the report. |

### ActionService

**Responsibility:** Execute a confirmed merge or branch update without
letting a stale or unauthorized request reach GitHub.

**Contained elements:**

| Element | Responsibility |
|---|---|
| Merge gate | Recheck the open state, approved review decision, clean merge state, allowed strategy, pending action, and confirmed head. |
| Branch update gate | Recheck the open state, behind merge state, pending action, confirmed head, and acting account write permission. |
| Acting account | Require a configured account with write permission; leave the action unavailable otherwise. The watching account supplies the observation. |
| Pending action | Persist the request in the shared per-pull-request slot before the GitHub call and clear it on a final result; it blocks either action. |
| Result | Normalize standalone and stacked merge responses to merged, enqueued, pending, failed, or refused; map a branch update to updated or failed with a reason. |
| Own-merge marker | Mark the merge requested through the inbox so the next state change is recorded read without a notification; a branch update leaves it unchanged. |
| Restart reconciliation | Settle a pending merge as "merge result unavailable" and a pending branch update as "branch update result unavailable". |

### GitHubApiAdapter

**Responsibility:** Fetch authored pull request observations for one account.

**Contained elements:**

| Element | Responsibility |
|---|---|
| Main query | Viewer login plus the 100 most recently updated authored pull requests across all states. |
| Known-PR query | Fetch known open, closed, and merged pull requests that fell outside the recent window by node ID within the 30-day tracking window. |
| Pagination | Follow `pageInfo` until exhausted or the safety bound is reached. |
| Error mapping | Distinguish authentication, rate limit, timeout, transport, and malformed-response failures. |

### JsonStateStore

**Responsibility:** Load and persist the watcher state without losing the
no-replay guarantee.

**Contained elements:**

| Element | Responsibility |
|---|---|
| Load | Missing file is empty state; version 1 or 2 migrates to version 3; corrupt or unknown-version files are quarantined. |
| Save | Write a temporary file in the same directory, flush, and rename. |
| Permissions | Create the state directory and file with private Unix permissions. |
| Versioning | Migrate version 1 additively; reject unknown versions rather than guessing. |

### ConfigLoader

**Responsibility:** Parse and validate the shared TOML document into
`AppConfig`, without resolving credentials or using a UI.

**Contained elements:**

| Element | Responsibility |
|---|---|
| Core settings | Accounts, event toggles, poll interval, GraphQL URL. |
| UI settings | Desktop, sound, sound file, urgency. |
| Validation | Unknown keys, one credential mode per account, mutual credential sources, gh login requirements, token-file path and permissions, loopback-only HTTP, sound-file existence. |

### Credential acquisition

**Responsibility:** Resolve one configured account to a GitHub token through its
declared credential mode, performing an interactive gh login only when the CLI
allows it.

**Contained elements:**

| Element | Responsibility |
|---|---|
| Environment source | Read a non-empty environment variable. |
| Command source | Run a helper through `/bin/sh -c` with a 10-second timeout and trim the output. |
| Token-file source | Expand `~`, require a regular file with no group/other access, read and trim the token. |
| gh OAuth source | Run `gh auth token --user <login>`, optionally retry after an interactive `gh auth login --web`, once per gh login per process. |
| Identity check | Compare the resolved token's `viewer.login` with the account's expected login before processing its pull requests. |

### Inbox

**Responsibility:** Build the watch-status and activity read model from the
persisted state and mark activity read.

**Contained elements:**

| Element | Responsibility |
|---|---|
| `InboxService` | View configured accounts, watched pull requests, and activity; mark one or all records read. |
| State version 3 | Bounded activity history (`ActivityRecord`) with a fetch time and an optional occurrence time, each watched pull request's involvement relations, the review decision, merge state, allowed strategies, acting accounts, pending action, merge result, branch update result, and own-merge marker, and a monotonic record id counter. |
| Watch scope | Global all/selected scope applied before observation and to the inbox/status read model; excluded records are hidden and retained in state. |

### CLI delivery

**Responsibility:** Turn one `Notification` from the core into a transcript
block, a desktop message, and at most one sound.

**Contained elements:**

| Element | Responsibility |
|---|---|
| TranscriptRenderer | Stable summary, per-pass digest with count, event lines, account failures, baselines, and empty-cycle text. |
| DesktopDelivery | Platform notification delivery of one digest per check pass through `notify-rust`. |
| SystemSoundPlayer | Choose the platform player, play the bundled WAV, fall back to the XDG hint. |
| RecordingDelivery | Record the same title and body for macOS E2E and diagnostics. |
