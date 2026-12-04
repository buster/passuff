# Glossary

`docs/glossary.md` is the sole vocabulary authority for this project. Structure,
boundaries, and relationships live in [the domain model](domain-model.md);
behaviour lives in the governing use-case contract and specifications.

Behavioural rules are owned by `watch-pull-requests` (`pr-activity-notification`),
`inspect-watch-status` (`watch-status`), `review-activity-inbox`
(`activity-inbox`), `review-pull-request-stacks` (`stacked-inbox`), and
`change-watch-scope` (`watch-scope`). This glossary defines terms; it does not
restate the rules.

| Term | Definition | Code symbol | Anti-terms |
|---|---|---|---|
| Account | A GitHub identity configured for observation, labelled locally and resolved to a GitHub login. | `Account` | user, profile, credential — a credential authenticates an account; it is not the account. |
| Credential mode | The declared way an account obtains its token: a gh OAuth session or a personal access token. | `CredentialSpec` | auth type, login method — the mode names the source, not the identity. |
| Expected login | The GitHub login an account declares; a resolved credential must belong to it. | `AccountConfig.expected_login` | username, owner — the expected login is a validation target. |
| gh session | The OAuth token the GitHub CLI stores for a login on this machine. | `CredentialSpec::GhOAuth` | gh token, OAuth secret — the session belongs to the operator's gh installation. |
| Personal access token | A GitHub token read from an environment variable, a helper command, or a token file, independent of the gh session. | `CredentialSpec::{Env,Command,File}` | password, secret — a token authenticates; it is not an account. |
| Terminal retirement | The rule that a watched pull request stops being observed once it is merged or closed, after its terminal transition is recorded; only the transition, a short-lived pull request, and a reopen are observed. | observation target selection | closed-PR filter — retirement is about observation, not visibility. |
| Token file | A file containing a personal access token, accepted only when group and other users cannot read or write it. | `CredentialSpec::File` | credentials file, secret file — the file holds one token for one account. |
| Account failure | A failure to observe one configured account, reported in the refresh report while other accounts continue. | `AccountFailure` | error — an error can be a configuration or state error; an account failure is scoped to one account. |
| Activity detail | The terminal inbox overlay for one activity record: the event summary, the occurrence time and fetch time, read state, and the matching pull request's key, title, state, CI result, and stack position. It never contains a comment or review body. | `ActivityDetail` | activity page, comment view — the detail shows the record, not the GitHub thread. |
| Activity record | A persisted, addressable record of one activity event with a fetch time, an optional occurrence time, and a read flag. | `ActivityRecord` | notification — a notification groups events; a record preserves one event. |
| Involvement relation | Why passuff watches a pull request: authored by the account, assigned to it, review requested from it, or review requested from a team it belongs to. | `Involvement` | reason, label — a relation says why a pull request is watched, not how it is displayed. |
| Focus | The configured set of involvement relations whose pull requests are shown, counted, and notified. It never changes what is fetched. | `FocusConfig` | filter — the inbox's activity filters narrow a view; the focus selects which watched pull requests belong to that view at all. |
| Occurrence time | When an activity event happened on GitHub, as reported by the source comment, review, pull request creation, merge, or close. It is absent for a CI failure or recovery. | `ActivityRecord.occurred_at` | event time, timestamp — a bare timestamp is ambiguous; the occurrence time is the reported one, not the fetch time. |
| Fetch time | When a check cycle first observed an activity event. It is the ordering and display fallback for an event without an occurrence time. | `ActivityRecord.observed_at` | poll time, check time — the fetch time is per record, not per cycle. |
| Activity event | A change on an authored pull request that is eligible for notification: a comment, a review, a CI result transition, or a pull request state change. | `ActivityEvent` | notification, update — a notification reports activity events; it is not one. |
| Authored pull request | A pull request whose author login belongs to the configured login set. | `AuthoredPullRequest` | my PR (informal), watched PR — a watched pull request is the observation record, not the GitHub object. |
| Repository | A GitHub resource identified by an owner/name pair that contains pull requests. | none (GitHub resource) | project, repo — project also names GitHub Projects boards and local work directories. |
| Baseline | The first recorded observation of an authored pull request, used to suppress notification of activity that already existed. | `Baseline` | snapshot — a snapshot is any observation; the baseline is the first one. |
| Bot comment | A comment authored by a GitHub bot account, identified by the bot marker on the author. | `ActivityClassifier` (bot filter) | automated comment — a human can automate a comment without being a bot account. |
| Check cycle | One observation pass over the observation targets of all configured accounts. | `PassuffCore::refresh_targeted`, `PassuffCore::refresh_reconciliation` | poll — an implementation mechanism, not the domain pass. |
| Change probe | A cheap GitHub query that reports which authored pull requests changed since the last accepted probe, plus the remaining API allowance. It produces no observation. | `PassuffCore::probe` | check cycle, poll — the probe reports a change; the check cycle classifies it. |
| Changed pull request | An authored pull request whose probe fingerprint differs from the last accepted probe, that is new to the probe, or whose state transitioned. | `ProbePullRequest` diff | updated pull request, modified pull request |
| CI result | The aggregate outcome of checks on the latest commit of an authored pull request. | `CiResult` | status, build — a build is one check; the CI result is the aggregate. |
| Comment | A written remark on a pull request, either a conversation comment or a review comment. | `ActivityEvent::Comment` | message, note — a notification is not a comment. |
| Configured login set | The union of GitHub logins resolved for all configured accounts whose credential matched their expected login. | `LoginSet` | owners, users — the set is identities, not people. |
| Developer | The person who owns the configured accounts and receives notifications. | none (actor) | user, customer |
| Event family | A configurable class of activity events: comments, reviews, CI failure, CI recovery, or state changes. | `EventToggles` | event type — a type is a value; a family is the configurable class. |
| Notification | A grouped report of activity events for one authored pull request. Delivery is performed by a UI adapter; the report itself has no delivery dependency. | `Notification` | alert, message — a message is a comment; an alert implies urgency the notification does not require. |
| Notification digest | The single delivered notification for one check pass: it names the total activity count and summarizes every per-pull-request notification. | `render_digest` | summary, batch — the digest is the delivery of the same activity, not a different event. |
| Notification sound | An audible signal requested once per notification when sound is enabled. | `NotificationsConfig.sound` | alarm, beep |
| Observation | A snapshot of one pull request selected for observation at one check cycle, including its comments, reviews, review comments, head commit, CI result, and state. | `AuthoredPullRequest` | poll — polling is the mechanism, not the observation. |
| Observation target | A pull request selected for one check cycle: a changed or new open pull request, a state transition, a short-lived pull request, or a discovered open assigned/review-requested pull request. | `relevant_targets` | filter, scope — the target set is one cycle's selection, not the watch scope. |
| Own action | A comment or review authored by a login in the configured login set. A state change is not an own action. | `ActivityClassifier` (own-action filter) | self comment — a merge or close is a state change and notifies. |
| Pull request key | The repository and number that identify a pull request. | `PullRequestKey` | PR id — the GitHub node ID is a different identifier. |
| Pull request stack | An ordered chain of pull requests in one repository, identified by a repository-scoped number and a total size, where each member has a 1-based position and the chain shares one ultimate base. On a watched member, passuff records the number, size, position, and base as `PullRequestStack`. | `PullRequestStack` | stack of commits — the members are pull requests, not commits. |
| Stack position | The 1-based ordinal of a pull request within its stack, counting from the bottom pull request closest to the ultimate base. | `PullRequestStack.position` | pull request number — number is repository identity, position is stack order. |
| Stack base | The branch that the whole stack ultimately targets. | `PullRequestStack.base` | pull request base — a pull request's base is its direct parent branch. |
| Reconciliation interval | The configured period between reconciliation passes in the live inbox; default one hour. | `AppConfig::reconciliation_interval_secs` | poll interval — the poll interval paces the headless watcher, not the live inbox pass. |
| Reconciliation pass | A check cycle that observes every watched open pull request and every open assigned or review-requested pull request regardless of the change probe. | `PassuffCore::refresh_reconciliation` | full cycle — the pass is bounded to open pull requests, not the full history. |
| Reopen | A transition of a known closed or merged pull request back to open; it resets the state-change report flag without a notification. | `ActivityClassifier` | unmerge — a reopen is not a merge reversal. |
| Review | A submitted assessment of a pull request with one of the states approved, changes requested, or commented. | `ActivityEvent::Review` | approval — approval is one review state. |
| Short-lived pull request | An authored pull request created after the account's last successful observation and merged or closed before the next observation. | `ActivityClassifier` | fast merge — a short-lived pull request is defined by the observation boundary, not speed. |
| Activity history | The bounded set of retained activity records with their read state. | `WatcherState.activity` | log, feed — the history is reviewed, not delivered. |
| Inbox | The read model of configured accounts, the watch scope, watched pull requests, and activity records. | `Inbox` | list, feed, tracked — the inbox includes the watch summary and reviewed history. |
| Read state | Whether an activity record has been acknowledged by the developer. | `ActivityRecord.read` | seen — a record can be seen but unread, or read after review. |
| Catch-up | The recording of activity that happened while a repository was outside the watch scope, delivered to the inbox without a notification. | none (check-cycle policy) | notification backlog, replay — catch-up is silent and records new gap activity. |
| Terminal UI | The full-screen inbox adapter over `InboxService` and the watch-scope picker over `ScopeEditor`; a second consumer of the read model, a configuration editor, and a watcher while it is open. | `TuiApp`, `ScopeEditor`, `ObservationSession` | dashboard, GUI — the terminal UI is a text interface. |
| Known repository | A repository that passuff has observed in an authored pull request or that appears in the watch scope. | none (read model) | full catalog — the known set is only what passuff has seen or the scope contains. |
| Watch scope | The set of repositories passuff observes: all repositories, or selected repositories, where an empty selected set observes none. | `WatchConfig` | filter, subscription — the scope is configuration, not a separate account. |
| Initial setup | The first-run flow that creates a validated configuration without storing a token value. | `SetupSession` | onboarding, wizard — setup is one linear prompt flow; it is not a hosted or multi-screen wizard. |
| Watched pull request | An authored pull request with a persisted observation record and a known baseline. | `WatchedPullRequest` | subscription, monitored repo |
| Watcher | The passuff process or open terminal inbox that performs check cycles: observation and classification live in the core; scheduling and delivery live in the UI adapter. | `passuff` process, `ObservationSession` | poller, monitor — a watcher is the product's observation role. |
| Watcher state | The persisted record of observations and already-notified activity across check cycles. | `WatcherState` | cache, database — the state is the durable observation record, not an implementation store. |
| Merge strategy | The method that determines how a pull request's commits enter its base branch: a merge commit, a squash into one commit, or a rebase of each commit. | `MergeStrategy` | merge method, merge mode: the strategy names the history, not the API parameter. |
| Review decision | GitHub's current aggregate review state for a pull request: approved, changes requested, or review required. | `PullRequestView.review_decision` | review state, approval decision: a review is one assessment; the review decision is the aggregate state. |
| Merge state | GitHub's readiness classification for a pull request: clean, blocked, behind, dirty, draft, unstable, unknown, or has hooks. | `PullRequestView.merge_state` | merge status, mergeable: the state is GitHub's classification, not a boolean. |
| Acting account | The configured account whose credential performs a GitHub mutation. | `acting_account` | active account, actor: the author created the pull request; the acting account performs the action. |
| Branch update | Bringing a pull request branch up to date with its base by rebasing onto it or merging it in, leaving the pull request open. | `BranchUpdate` | update branch, rebase branch: the update changes the branch, not the base. |
| Branch update method | The way a branch update brings the base into the branch: rebase the branch onto its base, or merge the base into the branch. | `BranchUpdateMethod` | merge strategy, merge method: the merge strategy determines how a merge enters the base; the branch update method changes the pull request branch without merging. |
| Branch update result | The outcome of a branch update request: updated or failed. | `BranchUpdateResult` | merge result: a branch update leaves the pull request open. |
| Merge result | The outcome of a merge request: merged, enqueued, pending, refused, or failed. | `MergeResult` | merge outcome, merge response: the result is the outcome of a request, not the readiness state. |
| Confirmed head | The head commit the developer saw and confirmed for an action; GitHub refuses the action if the head changed. | `expected_head_oid` | expected head, head pin: the confirmed head is the value the developer accepted. |
| Pending action | The recorded merge or branch update request on a watched pull request whose result has not arrived. | `PendingAction` | pending merge, in-flight action: the pending action is a record, not an activity event. |
| Merge queue | GitHub's queue that defers a merge until required checks pass instead of merging immediately. | none (GitHub mechanism) | async merge: the queue is GitHub's scheduling; an async merge is passuff's request. |

The pull-request-actions terms were confirmed 2026-12-04 and extended by the
branch update change. Their code symbols are realized by the archived
`passuff-merge-pull-request` change and the `passuff-update-pull-request-branch`
change.
