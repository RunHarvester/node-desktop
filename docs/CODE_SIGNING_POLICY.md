# Code signing policy

Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by
[SignPath Foundation](https://signpath.org).

This policy covers the Windows binaries and the Windows installer of RunHarvester Node that are published on the
[GitHub releases](https://github.com/RunHarvester/node-desktop/releases) of this repository. The Microsoft Store
package is signed by Microsoft on submission and is not covered here. macOS builds are not signed (see the
[README](../README.md#macos-unsigned-not-notarized)).

## What gets signed

- `rh-node-app.exe` (the desktop app) and `rh-node.exe` (the CLI), built from this repository.
- `RunHarvester-Node-<version>-windows-x86_64.exe`, the NSIS installer that carries them.

Nothing else is signed with this certificate: no third-party binaries, no builds made outside the release workflow.

## How a release is signed

1. A maintainer pushes a version tag `v<version>` on `main`.
2. The [release workflow](../.github/workflows/release.yml) builds the binaries on a GitHub-hosted Windows runner from
   that tag, with no local build steps involved.
3. The workflow submits the binaries to SignPath, then builds the installer from the signed binaries and submits it as
   well. Each signing request names the exact workflow run, commit and artifact; SignPath verifies that origin.
4. A maintainer approves each signing request in SignPath before anything is signed.
5. The signed files are attached to a draft release; a maintainer reviews it and publishes it.

Pull requests, forks and any workflow other than the tag-triggered release never have access to the signing secrets.

## Team roles

| Role | Who | Responsibility |
| --- | --- | --- |
| Committers and reviewers | [lekting](https://github.com/lekting) | write and review every change merged into `main` |
| Approvers | [lekting](https://github.com/lekting) | approve each signing request in SignPath |

All members use multi-factor authentication for GitHub and SignPath. Contributions from outside the team are merged
only after review by a committer.

## Privacy

RunHarvester Node is a network application: its purpose is to carry traffic for the user's own RunHarvester account.
It connects only to RunHarvester services (the API, the gateway and the update manifest) and, while sharing is on, to
the websites that the user's jobs open through it. It sends the RunHarvester servers its version, platform, a device
name and a public key at registration; it never records or reports which websites it carried. The
desktop app also asks `https://www.cloudflare.com/cdn-cgi/trace` for the public IP address and country that websites
see, each time sharing starts, and shows the answer to the user. It transfers no other information to other networked
systems unless the user asks for it.

## Reporting a problem

If you believe a binary signed under this policy is malicious or was not built from this repository, report it as
described in [SECURITY.md](../SECURITY.md).
