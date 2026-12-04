# Questions: pull-request-actions

## Q1: What does "approved" mean for the merge action?

- Status: open
- Blocks: the approval state in the read model and when the merge action is
  offered.
- Context: the request says "when a PR was approved". GitHub exposes a review
  decision (`APPROVED`, `CHANGES_REQUESTED`, `REVIEW_REQUIRED`) and a merge
  state (`CLEAN`, `BLOCKED`, `BEHIND`, `DIRTY`, `DRAFT`, `UNKNOWN`,
  `UNSTABLE`, `HAS_HOOKS`). Branch protection can require several approvals,
  specific reviewers, or passing checks. passuff currently stores only seen
  review ids, so it cannot show a current decision. The answer decides what the
  inbox displays and whether merge is offered before GitHub would accept it.
- Question: which observable condition should make the merge action available
  on a watched pull request?
- Options:
  1. **GitHub review decision approved**: show `reviewDecision` and offer
     merge when it is `APPROVED`.
     In practice: a pull request with one approving review shows "approved";
     merge is offered even when another required reviewer has not approved,
     and GitHub may refuse it.
     Gain: one native field; simple to display; matches the common meaning of
     "approved".
     Cost: approval is not readiness; a refusal from branch protection remains
     possible and must be reported.
  2. **Latest approving review by any login**: derive approval from the
     observed reviews.
     In practice: one approval offers merge, even if a later review requested
     changes.
     Gain: no new API field; works with the existing observation.
     Cost: ignores review order, dismissed reviews, stale approvals, and branch
     protection; it can offer a merge GitHub will reject.
  3. **Merge readiness**: offer merge only when `reviewDecision` is `APPROVED`
     and `mergeStateStatus` is `CLEAN`.
     In practice: a pull request with an approval but a failing required check
     shows "not ready" with the blocking reason; merge stays hidden.
     Gain: fewer refused merges; the developer sees why an approved pull
     request cannot merge.
     Cost: more fields and states to fetch, store, and explain; the state can
     change between display and action.
  4. **No client gate**: offer merge on every open watched pull request and
     let GitHub decide.
     In practice: merge is offered before any approval; GitHub refuses with a
     reason.
     Gain: no approval model and no new observation fields.
     Cost: contradicts the request's "when approved" condition and invites
     attempts to merge unready pull requests.
- Resolution: **Approved and clean (option 3)** because the request names an
  approval condition and the accuracy goal favors not offering an action GitHub
  will refuse; `reviewDecision` alone leaves branch protection refusals.
  Rejected: Review decision approved because it offers merges GitHub can refuse;
  Latest approving review because it is stale and ignores review order,
  dismissed reviews, and branch protection; No client gate because it
  contradicts the request and invites attempts to merge unready pull requests.
  Consequence: a repository with no required reviews and no approving review
  has no approved decision, so merge stays unavailable and the browser remains
  the fallback.

## Q2: What does "rebase the PR as a whole" mean?

- Status: open
- Blocks: the branch-update capability and its relationship to the merge
  strategies.
- Context: three different GitHub operations fit the phrase. The user's "if it
  is needed" suggests bringing a behind branch up to date, but the phrase could
  also mean rebase-and-merge, which is already one of the named merge
  strategies. A local rebase would need a checkout, which passuff does not
  have. The answer decides whether "rebase the PR" is a separate action from
  "rebase and merge".
- Question: which operation should the developer get from the inbox when they
  choose to rebase the pull request as a whole?
- Options:
  1. **Update the branch onto its base**: call `updatePullRequestBranch` with
     `updateMethod: REBASE`; the pull request stays open.
     In practice: a pull request behind `main` gets its commits replayed onto
     `main`; the head commit changes and the pull request becomes mergeable.
     Gain: matches the "if it is needed" reading; one action per branch state;
     GitHub supports it directly.
     Cost: rewrites the pull request head; reviewers see a changed history; a
     conflict can make the update fail.
  2. **Rebase-and-merge**: merge with the `REBASE` method; the pull request
     closes.
     In practice: the pull request's commits are replayed onto the base and the
     pull request is merged without a merge commit.
     Gain: no separate branch-update action; one merge control.
     Cost: the pull request must already be mergeable; it does not unblock a
     behind branch; the developer cannot rebase now and merge later.
  3. **Local rebase**: passuff obtains a local clone and runs a git rebase.
     In practice: passuff rewrites the branch on the developer's machine and
     pushes it.
     Gain: full control over the commit sequence.
     Cost: passuff has no repository checkout, no local git credentials, and no
     conflict resolution surface; this is a separate product area.
  4. **Both update and rebase-and-merge**: the branch action updates the
     branch; the merge action also offers rebase as a strategy.
     In practice: the developer rebases the branch first, reviews the result,
     then merges with squash or rebase.
     Gain: covers both readings.
     Cost: two distinct actions with similar names must be explained in the UI
     and the specs.
- Resolution: **Update the branch onto its base (option 1)** because "if it is
  needed" points to a behind branch, rebase-and-merge is already covered by the
  Q4 merge strategy, and a local rebase needs a checkout passuff does not have.
  The pull request stays open and the branch head changes.
  Rejected: Rebase-and-merge because it is already a merge strategy and does
  not unblock a behind branch; Local rebase because it needs a local checkout
  and is outside the Frame; Both because two similar actions would need
  explanation and the same outcomes are already covered by the merge strategy
  and the branch update.

## Q3: Which account performs the action?

- Status: open
- Blocks: the acting identity, credential resolution, and permission reporting.
- Context: the inbox flattens watched pull requests from every configured
  account. A merge or branch update uses one account's token, and write
  permission is per token. A pull request may be authored by one account and
  review-requested from another, or watched by both. The answer decides whether
  the action can be offered at all when no account has write access, and how
  the UI names the actor.
- Question: which configured account should act when the developer chooses
  merge or branch update?
- Options:
  1. **The account that watches the pull request**: use the account under
     whose observation the selected row was recorded.
     In practice: a pull request authored by the work account is merged with
     the work token; a review-requested pull request uses the account that
     received the request.
     Gain: the acting identity matches the reason passuff watches the pull
     request; no extra selection.
     Cost: a duplicate row from another account may act differently; an
     account without write permission makes the action unavailable even when
     another account could merge.
  2. **The developer chooses from accounts with write access**: a small
     account menu on the confirmation.
     In practice: the confirmation shows "merge as work" with a choice of
     work or personal; only accounts that can write appear.
     Gain: works when several accounts can act; makes the actor explicit.
     Cost: an extra choice on every action; discovering write access needs a
     permission check.
  3. **A configured default acting account**: one account label is the actor.
     In practice: every merge uses the work account unless configuration
     changes.
     Gain: one rule; no per-action choice.
     Cost: a personal pull request may need the default account to have write
     access; configuration grows a new key.
  4. **The gh CLI's active account**: delegate the action to `gh`.
     In practice: passuff runs `gh pr merge` and gh uses its active login.
     Gain: no token handling in passuff.
     Cost: passuff's per-account credentials and expected logins no longer
     govern the action; the active gh account may differ from the account
     watching the pull request; scripts and tests gain a gh dependency.
- Resolution: **Developer chooses from accounts with write access (option 2)**
  because the confirmed Frame says an account without write permission cannot
  block another account's action, and the multi-account case needs an explicit
  actor; the watching account is preselected when it can write.
  Rejected: The watching account because a read-only watching account would
  block the action even when another account can merge; a configured default
  because a personal pull request without that account's access would be
  blocked; the gh CLI's active account because it breaks the per-account
  credential and expected-login model and the actor may be wrong.

## Q4: Which merge strategies are offered?

- Status: open
- Blocks: the merge action menu and the merge request mapping.
- Context: the request names "squash and merge" and "rebase and merge". GitHub
  also offers a merge commit, and a repository can disable any of the three.
  The GraphQL pull request query does not fetch the repository's allowed merge
  methods. The answer decides which controls appear and what happens when the
  repository disallows the chosen method.
- Question: which merge strategies should the inbox offer?
- Options:
  1. **Squash and rebase only**: the two named strategies.
     In practice: the merge menu shows "Squash and merge" and "Rebase and
     merge"; a merge commit is not offered.
     Gain: matches the request exactly; two clear choices.
     Cost: a repository that requires merge commits cannot be served.
  2. **All three**: merge commit, squash, rebase.
     In practice: the menu shows three choices; a repository that disables one
     still shows it and GitHub refuses it unless the setting is fetched.
     Gain: complete GitHub parity.
     Cost: a third choice; needs the repository's allowed methods to avoid
     avoidable refusals.
  3. **Only methods the repository allows**: fetch the repository settings and
     show the enabled methods.
     In practice: a repository with squash-only shows one choice; the others
     are absent.
     Gain: no avoidable refusal; the UI matches the repository.
     Cost: an extra repository field and a fallback when it is unavailable.
  4. **One configured default strategy**: every merge uses a configured
     method; no menu.
     In practice: pressing merge uses squash because configuration says so.
     Gain: one keystroke; no per-action choice.
     Cost: the developer cannot choose a different history for one pull
     request without editing configuration.
  5. **Squash and rebase, filtered by the repository's allowed methods**: the
     menu offers squash and rebase when the repository allows them; a method
     the repository disables is hidden; if the repository allows neither, the
     action is unavailable with a reason.
     In practice: a squash-only repository shows only "Squash and merge"; a
     merge-commit-only repository shows that merging is unavailable and leaves
     the browser fallback.
     Gain: matches the named request; no avoidable refusal from a disabled
     method.
     Cost: needs the repository settings; a merge-commit-only repository cannot
     be served from the inbox.
- Resolution: **Squash and rebase, filtered by the repository's allowed
  methods (option 5)** because it keeps the two named strategies, avoids
  offering a method the repository will refuse, and does not add a merge
  commit the request did not name. Rejected: Squash and rebase only because it
  can offer a disabled method; All three because it adds a strategy the request
  did not name and can offer a disabled one; Only methods the repository allows
  because it adds merge commit; One configured default because it removes the
  per-request choice.

## Q5: What confirmation and result does a merge show?

- Status: open
- Blocks: the terminal interaction and the failure taxonomy.
- Context: a merge is not reversible by an unmerge; a revert is a new commit.
  The developer may be looking at a head commit that changed after approval,
  and branch protection or a merge queue can defer or refuse the merge. The
  answer decides how much the developer confirms and what the inbox reports
  after the request.
- Question: what should the developer confirm before a merge, and what result
  should the inbox show afterward?
- Options:
  1. **Confirm a dialog naming the pull request, strategy, and head commit**:
     the developer accepts; the request pins the head.
     In practice: "Merge acme/api#42 with squash at 1a2b3c? [y/N]"; a changed
     head makes GitHub refuse instead of merging unreviewed code.
     Gain: one deliberate step; stale confirmation is safe.
     Cost: one extra keystroke; a changed head requires a retry.
  2. **Require typing the pull request number**: strongest confirmation.
     In practice: the dialog asks for `42` before merging `acme/api#42`.
     Gain: accidental merges are very unlikely.
     Cost: friction for a routine action; slower with many pull requests.
  3. **Confirm without pinning the head**: dialog names the action; GitHub
     merges the current head.
     In practice: a push after the dialog opens is merged.
     Gain: no retry after a harmless push.
     Cost: the developer may merge code they did not see.
  4. **No confirmation; report the result**: the action runs immediately and
     the status line reports it.
     In practice: a keypress merges; the inbox shows "merged" or a refusal.
     Gain: fastest path.
     Cost: a mistyped key can merge a pull request; no deliberate boundary.
- Resolution: **Confirm a dialog naming the pull request, acting account,
  strategy, and confirmed head; pin the head (option 1)** because a merge is
  not reversible by an unmerge and the head can change after approval, so the
  request must carry the confirmed head and GitHub must refuse a changed one.
  The result shows merged, enqueued, pending, refused, or failed and refreshes
  the inbox. Rejected: typing the pull request number because the friction is
  disproportionate for a routine action; confirming without pinning the head
  because it can merge unseen code; no confirmation because a mistyped key can
  merge. Consequence: a stacked merge confirmation also names the downstack
  members (Q6).

## Q6: How are stacked pull requests merged?

- Status: open
- Blocks: the merge channel, the confirmation contents, and the result handling.
- Context: passuff already groups stacks. GitHub's asynchronous merge endpoint
  is required for stacked pull requests; a stack merge is atomic and merges
  every open pull request in the stack up to and including the selected one.
  The result can be pending, merged, enqueued, or failed, and branch protection
  is evaluated after the request is accepted. The answer decides whether a
  member merge can be offered as a single-pull-request action.
- Question: when the selected pull request belongs to a stack, what should the
  merge action do?
- Options:
  1. **Merge the selected member and let GitHub apply the stack rule**: the
     confirmation names the selected member and the downstack members that will
     merge with it.
     In practice: merging position 2 merges position 1 and position 2
     atomically; the result reports both.
     Gain: uses GitHub's supported path; the developer sees the real scope.
     Cost: the action affects several pull requests; the confirmation and the
     result must name them; the asynchronous result needs polling.
  2. **Offer stack merge as a separate action**: "merge this pull request" and
     "merge this stack" are distinct.
     In practice: merging the selected member alone is refused by GitHub unless
     the whole downstack is included; the separate stack action handles it.
     Gain: clear scope.
     Cost: two merge paths and two confirmations; the single-member path may
     not be supported by GitHub.
  3. **Refuse stacked merges in the first change**: merge only standalone pull
     requests; stacked rows open the browser.
     In practice: a stacked selected row shows "open in browser to merge".
     Gain: one simple merge path.
     Cost: the most complex pull requests are excluded; passuff already shows
     stacks, so the gap is visible.
  4. **Use the legacy synchronous endpoint**: merge only the selected member.
     In practice: the request is refused for stacked pull requests.
     Gain: one endpoint for all merges.
     Cost: GitHub documents that it does not support stacked pull requests; the
     action fails for the case the project explicitly models.
- Resolution: **Merge the selected member and let GitHub apply the stack rule
  (option 1)** because it uses GitHub's supported path and makes the real scope
  visible before the action. The confirmation and result name the selected
  member and every open downstack member that merges with it.
  Rejected: a separate stack action because GitHub's stack merge is atomic and
  the single-member path is not a separate supported effect; refusing stacked
  merges because passuff already models stacks and the gap would be visible;
  the legacy synchronous endpoint because GitHub documents that it does not
  support stacked pull requests.

## Q7: Does a merge the developer performs from the inbox notify?

- Status: open
- Blocks: the own-action notification rule and the activity record for an action
  the developer initiated.
- Context: `watch-pull-requests` R8 notifies on a merge or close regardless of
  the actor. R9 treats only comments and reviews by the configured login set as
  own actions; a state change is not an own action. A merge from the inbox is
  the developer's own state change. The action result already reports it, so a
  notification would duplicate the result, while the activity history still
  needs a decision.
- Question: when the developer merges a pull request from the inbox, should
  passuff notify, record the merge silently, or leave it unread without a
  notification?
- Options:
  1. **Suppress and record read**: no notification; one read activity record.
     In practice: the developer merges `acme/api#42`; the status line says
     merged; no desktop notification; the history shows a read "merged" row.
     Gain: no self-interruption; the history stays complete.
     Cost: the merge is not unread; the own-action rule gains a state-change
     exception.
  2. **Suppress and do not record**: no notification and no activity record.
     In practice: the action result is the only trace; the history has no merge
     row.
     Gain: no duplicate record.
     Cost: the activity history omits a state change the developer caused.
  3. **Notify like any merge**: the merge produces a notification.
     In practice: the developer merges `acme/api#42` and immediately gets a
     desktop notification saying it merged.
     Gain: one rule; no exception.
     Cost: self-interruption; the action result is duplicated.
  4. **Record unread without a notification**: no desktop notification; an
     unread activity record.
     In practice: the merge appears unread in the inbox without a sound.
     Gain: the developer can review it later.
     Cost: the unread count grows for an action the developer just took.
- Resolution: **Suppress and record read (option 1)** because the action
  result already reports the merge and the developer should not be interrupted
  by their own action; the activity history stays complete. The rule applies
  only to a merge passuff requested from the inbox. A merge the developer
  performs outside passuff remains a state change and still notifies under R8.
  Rejected: suppress and do not record because it omits a state change from the
  history; notify like any merge because it self-interrupts and duplicates the
  result; record unread without a notification because the unread count grows
  for an action the developer just took.
