# Reporting a security problem

Contact the project maintainer privately through the team's existing private
channel. External reporters can use GitHub's **Report a vulnerability** button
if available, or the public contact listed on the maintainer's GitHub profile.
If neither is available, request a private contact without posting details.

Include the affected component, expected behavior and a minimal example using
synthetic data. Never include a working credential, identity document or a
customer record in the report.

## If a key was exposed

1. Revoke or rotate it immediately with the provider. Tell the maintainer privately.
2. Check access logs and identify which environments used the key.
3. Update the affected secret through the appropriate environment administrator.
4. Remove exposed copies from the repository, logs and artifacts with the
   maintainer. Removing a file alone leaves earlier revisions accessible.
