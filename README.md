# Bambu Studio 複数アカウントランチャー

[Bambu Studio](https://github.com/bambulab/BambuStudio)で複数のアカウントを切り替えられるようにするアプリです。現状Windowsのみ対応しています。

## 機能

- プロファイルの切り替え
- プロファイルの作成、削除
- 同時起動による上書きの防止
- 引数パススルー

## 使い方

初回は`n`でプロファイルを作成すると、その時の設定内容(ログイン情報)がそのプロファイルとして保存されます。2つめ以降のアカウントは、`n`でプロファイルを作成し、そのプロファイルで起動した後、Bambuアカウントでログインします。このとき、Bambu Studioのウィンドウ内でログインするとWebView側にログイン情報が残り、別のアカウントでログインする際にログアウトしなければならなくなるので、「ブラウザでログイン」を選択してください。

ファイル名等の引数をパススルーするので、Fusion等から起動する時に挟んで毎回アカウントを指定することもできます。

プロファイルは対話的な指定のほか、`--profile <プロファイル名>`で指定することもできます。

## 仕組み

ネットワークプラグインの設定ファイル`BambuNetworkEngine.conf`のコピーを`BambuNetWorkEngine.conf_(プロファイル名)`という名前で複数用意し、どれか一つにハードリンクして選択します。このファイルは起動時に読み込まれ、終了時に保存されるので、起動中にプロファイルが切り替わると切替前のプロファイルで切替後のプロファイルが上書きされてしまいます。これを防ぐために、起動しようとしているプロファイルが起動中のプロファイルと異なる場合は、閉じてから開きなおすか、キャンセルするようにしています。

これ以外の設定ファイルはないので、`BambuNetworkEngine.conf_(プロファイル名)`のみコピーすれば、他のPCでも同じように使えます。

## ビルド

`gnullvm`ターゲットであればMSVCやMSYS2なしでビルドできます。

```powershell
rustup toolchain add stable-gnullvm
$env:CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER = "rust-lld"; cargo +stable-x86_64-pc-windows-gnullvm build --release
```

`gnu`ターゲットでは`dlltool.exe`が別途必要です (rust-lang/rust#103939, rust-lang/rust#128944)。