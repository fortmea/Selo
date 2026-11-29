# Selo's installer for rootshell. In a rootshell tab (its sh runs a script
# given with -c, not one piped to it):
#   sh -c "$(curl -fsSL https://fortmea.github.io/Selo/install.sh)"
# Downloads the newest installer (the newest release's, or the newest
# prerelease's while there is no release; releases.json, published with
# this page, says which: GitHub's API limits each address to 60 requests an
# hour), notes the network interfaces for pairing (a WebAssembly program
# cannot ask), and runs it. Run it again to reinstall Selo.
cd ~ || exit 1
[ -d bin ] || mkdir bin
[ -d .selo ] || mkdir .selo
echo "Downloading the Selo installer..."
url=$(curl -fsSL https://fortmea.github.io/Selo/releases.json | grep -o -m 1 '"installer": *"[^"]*"' | grep -o 'https://[^"]*')
if [ -z "$url" ]; then
  # The page is not there: GitHub's list (newest first).
  release=$(curl -fsSL "https://api.github.com/repos/fortmea/Selo/releases?per_page=30" \
    | grep -o -m 1 'download/v[0-9A-Za-z.-]*/selo-install.wasm')
  [ -n "$release" ] && url="https://github.com/fortmea/Selo/releases/$release"
fi
if [ -z "$url" ]; then
  echo "No Selo installer was found. Try again in a few minutes."
  exit 1
fi
curl -fsSL -o bin/selo-install.new "$url" || exit 1
mv -f bin/selo-install.new bin/selo-install.wasm || exit 1
ifconfig > .selo/ifconfig.txt 2>/dev/null
bin/selo-install.wasm
