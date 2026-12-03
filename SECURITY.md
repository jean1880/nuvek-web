# Security policy

## Supported versions

Only the latest release (and `master`) receives security fixes.

## Reporting a vulnerability

Please report vulnerabilities privately through GitHub's
[private vulnerability reporting](https://github.com/jean1880/nuvek-web/security/advisories/new),
not in a public issue. Only the maintainers see the report.

Include the version, the steps to reproduce and the impact you expect. Leave out real secrets,
tokens and hostnames: a placeholder shows the problem just as well.

You should get an acknowledgement within a week. Once a fix is released, the advisory is published
with credit to the reporter unless you prefer otherwise.

## Scope

nuvek-web is the shared scaffold for small Rust web services. Of particular interest:

- the static file server (`serve`) returning a file outside its root, through `..`, an encoded
  path or a symlink;
- a configuration value, or an environment variable it reads, reaching a log line or a response;
- an error response (`AppError`) that exposes an internal message, a path or a backtrace to the
  client;
- a health route that reveals more than whether the service is up.
