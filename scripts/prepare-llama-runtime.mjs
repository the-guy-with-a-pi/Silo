import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { access, chmod, cp, mkdir, mkdtemp, readFile, readdir, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';

const releaseTag = 'b13368';
const runtimeDirectory = resolve('src-tauri/resources/llama-runtime');
const windowsAsset = {
  name: 'llama-b13368-bin-win-vulkan-x64.zip',
  sha256: '77549767d85ad0fa04d8c5823394baad7b24ee032e2f444b065c65d51e125a07',
  executable: 'llama-server.exe',
};
const macAsset = {
  name: 'llama-b13368-bin-macos-arm64.tar.gz',
  sha256: '615d610946ca893197d29d6fe4fced29db4a65aafc06c6883617902cdf8b066c',
  executable: 'llama-server',
};

async function findExecutable(directory, executableName) {
  const entries = await readdir(directory, { withFileTypes: true });
  for (const entry of entries) {
    const path = join(directory, entry.name);
    if (entry.isFile() && entry.name === executableName) return path;
    if (entry.isDirectory()) {
      const found = await findExecutable(path, executableName);
      if (found) return found;
    }
  }
  return null;
}

function expectedAsset() {
  if (process.platform === 'win32' && process.arch === 'x64') return windowsAsset;
  if (process.platform === 'darwin' && process.arch === 'arm64') return macAsset;
  throw new Error(`No bundled llama.cpp runtime is defined for ${process.platform}/${process.arch}.`);
}

async function verifiedDownload(asset) {
  const cachePath = join(tmpdir(), asset.name);
  try {
    const cached = await readFile(cachePath);
    if (createHash('sha256').update(cached).digest('hex') === asset.sha256) return cachePath;
  } catch (error) {
    if (error.code !== 'ENOENT') throw error;
  }

  const releaseResponse = await fetch(`https://api.github.com/repos/ggml-org/llama.cpp/releases/tags/${releaseTag}`, {
    headers: { Accept: 'application/vnd.github+json', 'User-Agent': 'Silo-runtime-builder' },
  });
  if (!releaseResponse.ok) throw new Error(`Could not inspect llama.cpp release: HTTP ${releaseResponse.status}.`);
  const release = await releaseResponse.json();
  const metadata = release.assets.find(item => item.name === asset.name);
  if (!metadata || metadata.digest !== `sha256:${asset.sha256}`) {
    throw new Error(`The pinned llama.cpp release checksum changed or its ${asset.name} asset is missing.`);
  }

  const response = await fetch(metadata.browser_download_url);
  if (!response.ok) throw new Error(`Could not download llama.cpp runtime: HTTP ${response.status}.`);
  const contents = Buffer.from(await response.arrayBuffer());
  if (createHash('sha256').update(contents).digest('hex') !== asset.sha256) {
    throw new Error('The downloaded llama.cpp runtime failed SHA-256 verification.');
  }
  await writeFile(cachePath, contents);
  return cachePath;
}

async function stageRuntime(asset, archive) {
  const temporary = await mkdtemp(join(tmpdir(), 'silo-runtime-'));
  const extracted = join(temporary, 'extracted');
  await mkdir(extracted);
  try {
    if (process.platform === 'win32') {
      const quote = value => `'${value.replaceAll("'", "''")}'`;
      execFileSync('powershell.exe', [
        '-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass', '-Command',
        `Expand-Archive -LiteralPath ${quote(archive)} -DestinationPath ${quote(extracted)} -Force`,
      ], { stdio: 'inherit' });
    } else {
      execFileSync('tar', ['-xzf', archive, '-C', extracted], { stdio: 'inherit' });
    }

    const executable = await findExecutable(extracted, asset.executable);
    if (!executable) {
      throw new Error(`The ${asset.name} archive contains no ${asset.executable}.`);
    }

    let contents = extracted;
    if (dirname(executable) !== extracted) {
      const topLevel = await readdir(extracted, { withFileTypes: true });
      if (topLevel.length === 1 && topLevel[0].isDirectory()) {
        contents = join(extracted, topLevel[0].name);
      }
    }
    await rm(runtimeDirectory, { recursive: true, force: true });
    await mkdir(runtimeDirectory, { recursive: true });
    await cp(contents, runtimeDirectory, { recursive: true });
    if (process.platform === 'darwin') await chmod(join(runtimeDirectory, asset.executable), 0o755);
    await writeFile(join(runtimeDirectory, 'runtime-version.txt'), `${releaseTag}\n`);
    const license = await readFile(resolve('third-party-licenses/llama.cpp-MIT.txt'));
    await writeFile(join(runtimeDirectory, 'llama.cpp-MIT.txt'), license);
  } finally {
    await rm(temporary, { recursive: true, force: true });
  }
}

async function main() {
  const asset = expectedAsset();
  try {
    await access(join(runtimeDirectory, 'runtime-version.txt'));
    const version = (await readFile(join(runtimeDirectory, 'runtime-version.txt'), 'utf8')).trim();
    await access(join(runtimeDirectory, asset.executable));
    await access(join(runtimeDirectory, 'llama.cpp-MIT.txt'));
    if (version === releaseTag) {
      console.log(`Using bundled llama.cpp ${releaseTag} (${asset.name}).`);
      return;
    }
  } catch (error) {
    if (error.code !== 'ENOENT') throw error;
  }
  const archive = await verifiedDownload(asset);
  await stageRuntime(asset, archive);
  console.log(`Prepared llama.cpp ${releaseTag} for ${process.platform}/${process.arch}.`);
}

main().catch(error => {
  console.error(`Could not prepare the bundled llama.cpp runtime: ${error.message}`);
  process.exitCode = 1;
});
