# Security Policy

## Supported versions

| Version | Supported |
| --- | --- |
| `0.1.x` | Yes |
| Earlier | No |

The first release has not been published yet. Once `0.1.0` is available, security
fixes are issued for the latest `0.1.x` release.

## Reporting a vulnerability

Do not open a public issue, discussion or pull request for a security problem.

Report vulnerabilities through either channel:

- GitHub private vulnerability reporting:
  <https://github.com/Alaric-senpai/mote/security/advisories/new>
- Email: <ckagenou96@gmail.com>

Include the affected version, the operating system, the steps required to
reproduce the problem, and any proof-of-concept material. Remove credentials and
personal data from the report.

## Response times

| Stage | Target |
| --- | --- |
| Acknowledgement | Within 3 business days |
| Initial assessment | Within 10 business days |
| Fix or mitigation plan | Within 30 days of confirmation |

These targets describe normal operation. Complex issues may take longer; the
reporter receives an update when the timeline changes.

## Disclosure

Reports are handled privately. A coordinated disclosure is published after a
fix is available, or after 90 days from the initial report, whichever comes
first. Reporters are credited unless they request otherwise.

## Scope

The following are in scope:

- The Mote desktop application and every crate in this repository.
- Credential handling, the operating system keychain integration, and update
  verification.
- The website application in `sites/`, including its forms and build process.

The following are out of scope:

- Vulnerabilities in third-party software that Mote does not modify. Report
  those to the upstream project.
- Social engineering, denial of service against third-party services, and
  physical access attacks.
- Findings that require a compromised operating system account or root
  privileges.

## Safe harbor

Security research conducted in good faith under this policy is authorized. Mote
will not pursue legal action for research that avoids privacy violations,
service disruption and data loss. Test only against your own installation and
your own repositories.
