# Security

Please report vulnerabilities privately through GitHub's "Report a vulnerability" form on this
repository, not through public issues. Include the version, the platform and the steps to
reproduce. You will get an answer within seven days.

Modules are compiled into the app and run in the same process. The module rules in
`modules/README.md` and the checks in `cargo xtask` are guard rails, not a sandbox: a report that a
module can bypass them is welcome.
