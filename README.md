# rwc

ファイルの行数・文字数・バイト数を表示するコマンドラインツールです。

## 使い方

```
cargo run -- <ファイル名>
```

例：

```
cargo run -- sample/hello.txt
```

出力：

```
lines: 3  chars: 16  bytes: 16
```

## 開発

```
cargo build
cargo test
```
