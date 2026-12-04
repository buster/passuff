# 3. Context and Scope

## Business context

passuff sits between the developer's GitHub accounts and the local desktop. It
reads pull request activity from GitHub and turns eligible changes into
notifications. It writes only the merge or branch update the developer confirms.

```mermaid
flowchart LR
    developer["Developer"] -->|configures accounts and starts| passuff["passuff"]
    passuff -->|observes authored pull requests| github["GitHub"]
    passuff -->|merge request for an approved pull request| github
    passuff -->|branch update for a behind pull request| github
    github -->|activity| passuff
    passuff -->|desktop notification| desktop["Desktop notification surface"]
    passuff -->|notification sound| audio["Audio player"]
```

| Partner / User | Input to system | Output from system |
|---|---|---|
| Developer | Account configuration, start/check command, interrupt | Grouped notification transcript, desktop notification, sound |
| GitHub | Authored pull requests, comments, reviews, CI results, pull request state | GraphQL queries; the confirmed merge or branch update mutation, or the asynchronous REST merge request for a stack; no other mutations |
| Desktop notification surface | Accepted notification requests | Visible notification or a delivery error |
| Audio player | Sound file path | Audible sound or a playback error |

## Technical context

```mermaid
flowchart LR
    passuff -->|GraphQL reads, the merge and branch update mutations; asynchronous REST merge| github["GitHub API"]
    passuff -->|D-Bus org.freedesktop.Notifications| desktop["Desktop notification service"]
    passuff -->|JSON lines when PASSUFF_NOTIFICATION_LOG is set| log["Notification log file"]
    passuff -->|process invocation| player["afplay / paplay / pw-play / aplay"]
    passuff -->|read and write| files["Config and state files"]
    passuff -->|read| credentials["Environment variables, helper commands, and token files"]
    passuff -->|token and browser login| ghcli["gh CLI"]
```

| Interface | Technology / Protocol | Direction |
|---|---|---|
| GitHub observation | GraphQL over HTTPS, one `POST` per named operation: `PassuffViewer`, `PassuffProbe`, `PassuffAuthored`, `PassuffDiscovery`, `PassuffObserve` | Outbound |
| Desktop notification on Linux | D-Bus `org.freedesktop.Notifications` | Outbound |
| Desktop notification on macOS | macOS notification surface through `notify-rust` | Outbound |
| Notification log | JSON lines appended to the path in `PASSUFF_NOTIFICATION_LOG`, replacing the platform notification surface | Write |
| Environment seams | `PASSUFF_NOTIFICATION_LOG`, `PASSUFF_SOUND_PLAYER`, `PASSUFF_GRAPHQL_URL` | Read |
| Sound playback | Child process: `afplay`, `paplay`, `pw-play`, or `aplay`; `PASSUFF_SOUND_PLAYER` replaces detection | Outbound |
| Configuration | TOML file | Read and write |
| Persisted observation | Versioned JSON file plus atomic replacement | Read and write |
| Credentials | Environment variable, `/bin/sh -c` command output, permission-checked token file, or gh OAuth session | Read |
| Interactive authentication | gh CLI browser login (`gh auth login --web`) | Outbound, interactive |
| Terminal transcript | Standard output and standard error | Write |
| GitHub stack metadata | GraphQL `stack` and `stackEntry` fields on authored pull requests | Read-only, preview-gated |
| GitHub merge write | GraphQL `mergePullRequest` for standalone pull requests; REST `PUT /repos/{owner}/{repo}/pulls/{number}/merge-async` for stacks | Outbound, write |
| GitHub branch update write | GraphQL `updatePullRequestBranch` with `pullRequestId`, `expectedHeadOid`, and `updateMethod` (`REBASE` or `MERGE`) | Outbound, write |
| Status, inbox, and read | Terminal output over the local configuration and state; no GitHub call | Read and write state |
| Terminal inbox (open) | GitHub GraphQL change probe and, on a change, a check cycle; the confirmed merge or branch update; terminal rendering | Read-only GitHub except the confirmed merge or branch update; read and write state |
| Pull request in the browser | Platform opener (`xdg-open` on Linux, `open` on macOS) with the recorded pull request URL | Outbound |

## Scope boundaries

Inside: authored pull request observation, activity classification, grouping,
stack membership recording, stacked inbox grouping, watch-scope editing,
first-run setup, the confirmed merge and branch update actions, desktop
delivery, sound, configuration, state, and the CLI.

Outside: GitHub mutations other than the confirmed merge or branch update;
conflict resolution, local history rewriting, and local pushes; stack creation
or modification; per-account watch scope; a full repository catalog; webhooks;
a hosted service; review of code diffs; non-authored pull requests; remote push
channels; Windows; and a graphical interface.
