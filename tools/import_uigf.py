"""从固定版本的本地上游压缩包导入或核验 Rust 客户端及中文注释。"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import zipfile

ROOT = Path(__file__).resolve().parents[1]
REV = '7c3107f95b72e7324af966b2e8989eb8375e5fc7'
DIGEST = 'af8d4aa79dfbfe334ed21aed9477cf1dfc219ca6e2bec470e718f242f9351d45'
TRANSLATIONS = json.loads((ROOT / 'tools/uigf_zh.json').read_text(encoding='utf-8'))


def translate(match):
    prefix, text = match.groups()
    if text.startswith('Options to be passed to '):
        return prefix + '调用 ' + text.removeprefix('Options to be passed to ') + ' 时使用的选项。'
    if text.startswith('Options used when creating a '):
        return prefix + '创建 ' + text.removeprefix('Options used when creating a ') + ' 时使用的选项。'
    if client := re.fullmatch(r'Creates a new (\w+) requiring no authentication\.', text):
        return prefix + f'创建无需身份验证的 `{client[1]}`。'
    if client := re.fullmatch(r'Returns a new instance of (\w+)\.', text):
        return prefix + f'返回新的 `{client[1]}` 实例。'
    if text not in TRANSLATIONS:
        raise SystemExit(f'缺少上游注释的中文翻译：{text}')
    return prefix + TRANSLATIONS[text]


def localize(raw):
    # 上游固定版本的注释均独占一行，只替换注释正文，保留 Rust 代码和文档链接。
    return re.sub(r'^([ \t]*//[/!]?[ \t]+)([^\r\n]+)', translate,
                  raw.decode('utf-8'), flags=re.MULTILINE).encode('utf-8')


def files(archive):
    prefix = f'mihoyo-api-sdk-{REV}/generated/clients/rust/'
    for name in archive.namelist():
        if not name.startswith(prefix) or name.endswith('/'):
            continue
        rel = name[len(prefix):]
        raw = archive.read(name)
        if rel.startswith('src/') and rel.endswith('.rs'):
            if rel == 'src/lib.rs':
                # 生成的子模块会从包根引用这两个模块。
                raw = raw.replace(b'mod generated;', b'pub(crate) mod generated;')
                raw = raw.replace(b'mod ds_operation_map;', b'pub(crate) mod ds_operation_map;')
                raw = raw.replace(b'#![cfg_attr(docsrs, feature(doc_cfg))]\n', b'')
            yield 'src/uigf/' + rel[4:], raw
        elif rel == 'tests/ds.rs':
            yield 'tests/upstream/ds.rs', raw.replace(b'uigf_mihoyo::', b'ninix_hoyo_sdk::')
        elif rel == 'LICENSE':
            yield 'LICENSE-UIGF', raw
        elif rel == 'services.json':
            yield rel, raw


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('archive', type=Path)
    p.add_argument('--check', action='store_true')
    opts = p.parse_args()
    if hashlib.sha256(opts.archive.read_bytes()).hexdigest() != DIGEST:
        raise SystemExit('压缩包 SHA-256 校验失败')
    with zipfile.ZipFile(opts.archive) as z:
        expected = dict(files(z))
    if not expected or 'src/uigf/lib.rs' not in expected:
        raise SystemExit('压缩包缺少 Rust 源码')
    for name, raw in expected.items():
        path = ROOT / name
        raw = raw.replace(b'\r\n', b'\n')
        output = localize(raw) if name.endswith('.rs') else raw
        current = path.read_bytes().replace(b'\r\n', b'\n') if path.is_file() else None
        if current == output:
            continue
        # 仅允许补充缺失文件或转换原版注释，遇到其他本地修改立即停止。
        if opts.check or current not in (None, raw):
            raise SystemExit(f'文件缺失或与上游预期不符：{name}')
        path.parent.mkdir(exist_ok=True, parents=True)
        path.write_bytes(output)
    print(f'UIGF {REV}，已核验 {len(expected)} 个文件')


if __name__ == '__main__':
    main()
