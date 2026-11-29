# Selo's installer for rootshell. In a rootshell tab (its sh runs a script
# given with -c, not one piped to it):
#   sh -c "$(curl -fsSL https://fortmea.github.io/Selo/install.sh)"
# Downloads the newest installer (the newest release's, or the newest
# prerelease's while there is no release), notes the network interfaces for
# pairing (a WebAssembly program cannot ask), and runs it. Run it again to
# reinstall Selo.
cd ~ || exit 1
[ -d bin ] || mkdir bin
[ -d .selo ] || mkdir .selo
echo "Downloading the Selo installer..."
if curl -fsL -o bin/selo-install.new https://github.com/fortmea/Selo/releases/latest/download/selo-install.wasm; then
  :
else
  # GitHub lists releases newest first.
  curl -fsSL -o .selo/releases.json "https://api.github.com/repos/fortmea/Selo/releases?per_page=30" || exit 1
  release=$(grep -o -m 1 'download/v[0-9A-Za-z.-]*/selo-install.wasm' .selo/releases.json)
  rm -f .selo/releases.json
  if [ -z "$release" ]; then
    echo "No Selo installer was found on GitHub. Try again later."
    exit 1
  fi
  curl -fsSL -o bin/selo-install.new "https://github.com/fortmea/Selo/releases/$release" || exit 1
fi
mv -f bin/selo-install.new bin/selo-install.wasm || exit 1
ifconfig > .selo/ifconfig.txt 2>/dev/null
bin/selo-install.wasm
