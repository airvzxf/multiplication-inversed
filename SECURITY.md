# Security policy

## Supported versions

Only the latest release gets fixes. Older releases stay available but are
not patched.

## Reporting a vulnerability

Please report it privately through GitHub:
[Report a vulnerability](https://github.com/airvzxf/multiplication-inversed/security/advisories/new)
(the **Security** tab, then **Report a vulnerability**). Do not open a public
issue for it.

Include the version (`multiplication-inversed --version`), the platform, and
the command or the library call that shows the problem. You will get an
answer as soon as possible; once a fix is released, the advisory is
published with credit to you unless you prefer otherwise.

Not a vulnerability: a slow factorization. The search is exponential in
the number of digits by design (see "What it costs" in the README).
