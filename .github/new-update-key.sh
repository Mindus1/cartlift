#!/usr/bin/env bash
# Makes the key that signs updates. The owner of the repository runs it once:
#   .github/new-update-key.sh <file for the secret half, outside of the repository>
# Its secret half goes to GitHub, where only releases can use it, and into the file. Nothing prints it.
set -euo pipefail
file=${1:?Name a file for the secret half, outside of the repository.}
root=$(cd "$(dirname "$0")/.." && pwd)

if [ -e "$file" ]; then
  echo "$file exists already. A second key would lock out everybody who has the first one." >&2
  exit 1
fi
mkdir -p "$(dirname "$file")"
folder=$(cd "$(dirname "$file")" && pwd)
case "$folder/" in
  "$root"/*) echo "The secret half must not be inside the repository." >&2; exit 1 ;;
esac

umask 077
openssl genpkey -algorithm ed25519 -out "$file"
# The last 32 bytes of the public half are the key itself.
openssl pkey -in "$file" -pubout -outform DER | tail -c 32 | od -An -vtx1 | tr -d ' \n' > "$root/assets/update-key.txt"
echo >> "$root/assets/update-key.txt"

if [ "${2:-}" != --only-here ]; then
  repository=$(cd "$root" && gh repo view --json nameWithOwner --jq .nameWithOwner)
  # Only tags of versions may use it.
  gh api --silent --method PUT "repos/$repository/environments/release" \
    -F 'deployment_branch_policy[protected_branches]=false' -F 'deployment_branch_policy[custom_branch_policies]=true'
  gh api --silent --method POST "repos/$repository/environments/release/deployment-branch-policies" -f name='v*' -f type=tag
  gh secret set UPDATE_KEY --repo "$repository" --env release < "$file"
fi

echo "The public half is in assets/update-key.txt and belongs into the repository."
echo "The secret half is in $file."
echo "Copy it into your password manager and delete the file. If it is lost, no installed Cartlift can update itself any more."
