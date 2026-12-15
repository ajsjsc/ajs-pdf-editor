# AJS PDF Editor – bản sửa đổi của PdfCraft

AJS PDF Editor là bản sửa đổi của [PdfCraft](https://github.com/storytold/pdfcraft), do ArtCraft team và những người đóng góp cho PdfCraft phát triển, phát hành theo giấy phép MIT OR Apache-2.0. AJS (AutoLISP Just Simple, https://lisp.vn) chỉnh sửa và phân phối bản này kèm các plugin AutoCAD. ArtCraft team không làm ra, không tài trợ và không xác nhận bản này.

## Các thay đổi so với upstream

| Thay đổi | Ở đâu |
|---|---|
| **Tắt tự cập nhật:** không kiểm tra GitHub khi khởi động; Help ▸ "Updates from AJS…" mở trang phát hành https://github.com/ajsjsc/ajs-pdf-editor/releases/latest (bản cài qua bộ cài AJS: AppCode `APE`, miễn phí) | `apps/pdfcraft/src/main.rs` (`set_startup_update_check(false)`), `crates/ui-egui/src/platform/updates.rs`, `crates/ui-egui/src/commands.rs` |
| **Đổi tên** "PdfCraft" → "AJS PDF Editor" trong mọi chuỗi hiển thị, thông tin exe, tiêu đề cửa sổ, thư mục dữ liệu | `tools/ajs/rebrand.pl` (chỉ sửa nội dung chuỗi trong mã Rust và bảng dịch `*.tsv`; giữ tên kiểu, định danh nội bộ và câu ghi nguồn gốc) |
| **Gỡ nhãn hiệu ArtCraft:** xoá `docs/brand/`, thay logo trong About và Home bằng logo AJS | `crates/ui-egui/src/brand.rs` (logo AJS cho Home), `dialogs/about.rs` (icon APE trong About), `home.rs` |
| **Icon APE** (logo APE phương án A, duyệt 19/11/2026, nguồn `_Branding/APE`) | `assets/app-icon/pdfcraft.ico`, `hicolor/*`, `pdfcraft-1024.png`, `assets/ajs/` |
| **Link** Help, About, Home trỏ về AJS; giữ link mã nguồn PdfCraft gốc | `crates/engine/src/links.rs`, `crates/engine/src/commands.rs`, `crates/ui-egui/src/menus.rs` |
| **Ghi nguồn gốc** trong About, `NOTICE`, thông tin bản quyền của exe | `dialogs/about.rs`, `NOTICE`, `apps/*/build.rs` |
| **Bản dịch:** từ PdfCraft 0.21 bảng dịch nằm ở repo [storytold/craft-i18n](https://github.com/storytold/craft-i18n) (commit ghi trong `craft-i18n.rev`). Khi đóng gói, `rebrand.pl --catalogs` đổi tên trong bản sao các bảng dịch và nối thêm chuỗi tiếng Việt riêng của AJS | `tools/ajs/rebrand.pl`, `tools/ajs/i18n/vi.tsv`, `tools/ajs/package.ps1` (`-CraftI18n`) |
| **Tạo shortcut lên desktop:** Help ▸ "Create desktop shortcut" tạo `AJS PDF Editor.lnk` trên màn hình nền (Windows), trỏ tới exe đang chạy; cùng tên tệp với shortcut D2P tạo khi cài/cập nhật nên không bị trùng | `crates/platform/src/desktop_shortcut.rs`, `crates/engine/src/commands.rs`, `crates/ui-egui/src/commands.rs`, `menus.rs`, `platform/updates.rs` |
| **"Open with" cho tệp PDF:** Help ▸ "Add to “Open with” for PDF files" / "Remove from…" đăng ký (hoặc gỡ) exe đang chạy cho `.pdf` trong "Mở bằng" và Settings ▸ Default apps, chỉ cho người dùng hiện tại (HKCU, không cần quyền admin): ProgID `AJSPdfEditor.Document`, `.pdf\OpenWithProgids`, `Applications\AJSPdfEditor.exe`, `Software\AJS\AJS PDF Editor\Capabilities`, `RegisteredApplications`. Không giành ứng dụng mặc định; người dùng tự chọn | `crates/platform/src/pdf_open_with.rs`, `crates/engine/src/commands.rs`, `crates/ui-egui/src/commands.rs`, `menus.rs`, `platform/updates.rs` |
| **Trợ lý AI (phần tích hợp do autolisp.vn viết):** All tools ▸ Trợ lý AI và Window ▸ "AI assistant…" / "AI settings…". Người dùng tự nhập khóa API của mình cho OpenAI, Anthropic (Claude), Google Gemini hoặc máy chủ tương thích OpenAI (Ollama, LM Studio, OpenRouter…), chọn agent (Hỏi về tài liệu, Tóm tắt, Dịch, Soát lỗi, Trích xuất số liệu) và mô hình. Tắt cho tới khi có kết nối; chỉ gửi khi bấm Gửi; khóa mã hoá DPAPI theo tài khoản Windows; cần quyền sao chép của tài liệu. Cửa sổ có logo AJS và dòng ghi công autolisp.vn. Không chạy được ở bản web. Headless: tool `ai_providers`, `ai_context` (dựng yêu cầu, không gửi). Phần gọi HTTPS chỉ nằm trong app giao diện, nên `pdfcraft-cli` vẫn không mở socket (`cargo xtask netcheck`) | `crates/ai/` (`pdfcraft-ai`: provider, agent, ngữ cảnh tài liệu, không có mã mạng), `crates/ui-egui/src/ai.rs`, `ai/window.rs`, `ai/ui.rs` (vài control egui thay cho `widgets`/`theme` mà upstream gỡ từ 0.22), `ai/http.rs`, cấu hình lưu ở mục `[ai]` của `config.toml` (`app/settings.rs`, `app/prefs.rs`; lần đầu chạy 0.23 tự nhập từ `app.ron` cũ), `crates/platform/src/secret.rs`, `crates/automation/src/ai.rs`, `crates/engine/src/catalog.rs`, `commands.rs`, `parity/acrobat-features.toml` (`misc.ai-assistant-byo`) |
| **Tiêu đề cửa sổ** theo quy định chung của AJS cho mọi ứng dụng độc lập: `{tên app} \| autolisp.vn`, đặt sau tên tài liệu khi có tài liệu đang mở (`hop-dong.pdf — AJS PDF Editor \| autolisp.vn`) | `crates/ui-egui/src/lib.rs` (`WINDOW_TITLE`), `app.rs` (`sync_titles`), `apps/pdfcraft/src/main.rs` |
| **Font Latin không nhúng hiển thị bằng font cài sẵn (chỉ trên màn hình):** PDF xuất từ AutoCAD hay Office thường dùng Arial, Times New Roman, Tahoma… không nhúng, dạng Type 0 `Identity-H`, mỗi mã là số glyph của font gốc. Upstream đọc theo bảng thứ tự Macintosh, chỉ đúng 258 glyph đầu nên chữ tiếng Việt có dấu bị bỏ trống. Trình xem (`RenderConfig::system_fonts`) nay dùng font cài sẵn trên máy có đúng PostScript name đó (Arial, Times New Roman, Courier New, Tahoma, Verdana, Calibri, Segoe UI); xuất, in và OCR vẫn dùng font thay thế chuẩn. `PDFCRAFT_SYSTEM_FONTS=0` để tắt. Đã báo upstream ở storytold/pdfcraft#9439 | `crates/render/src/system_latin_font.rs`, `crates/render/src/raster.rs` (`RenderConfig::settings`), test `raster/tests/non_embedded_arial.rs` |

Tên exe phát hành: `AJSPdfEditor.exe` (giao diện) và `AJSPdfEditor-cli.exe` (dòng lệnh, dùng cho D2P ghép/tách/bookmark). Tên crate và tên tệp build trong `target\` vẫn là `pdfcraft`, để việc đồng bộ upstream ít xung đột.

## Nhánh

- `ajs/main`: bản AJS; mọi thay đổi của AJS nằm ở đây.
- Remote `upstream` = `https://github.com/storytold/pdfcraft.git`; chỉ đồng bộ theo **tag phát hành** (`v0.18.0`, …).

## Cập nhật lên bản PdfCraft mới (admin quyết định thời điểm)

AJS PDF Editor không tự kiểm tra hay tự cập nhật. Khi admin muốn đưa bản mới tới người dùng:

```powershell
cd C:\Dev\ajs-pdf-editor
tools\ajs\sync-upstream.ps1 -Tag v0.24.0          # merge tag, đổi tên lại, kiểm tra các thay đổi AJS
tools\ajs\package.ps1 -CraftFonts C:\Dev\craft-fonts -CraftI18n C:\Dev\craft-i18n
```

1. `sync-upstream.ps1` dừng nếu có xung đột và liệt kê các tệp bị xung đột. Khi gỡ xung đột phải giữ đủ các thay đổi trong bảng trên, rồi chạy lại script.
2. `craft-fonts` phải checkout đúng revision ghi trong `.github/workflows/release.yml` (`craft-fonts-ref`) của tag mới; `craft-i18n` (clone `https://github.com/storytold/craft-i18n`) phải checkout đúng commit trong `craft-i18n.rev` (script tự kiểm tra).
3. Kiểm tra bản build: mở PDF do D2P in ra, ghi chú, ký, lưu; chạy script ghép/tách/bookmark của D2P bằng `AJSPdfEditor-cli.exe run --script … --report`.
4. Đưa zip lên kênh phát hành của AJS (AJS Plugin Updater / `lics.autolisp.vn`).

## Build

- Rust stable (MSVC) ≥ `rust-version` trong `Cargo.toml`, Windows SDK (rc.exe), mạng (lần đầu tải crate và model OCR).
- `tools\ajs\package.ps1` build giống bản chính thức: CRT tĩnh, bắt buộc nhúng icon/VERSIONINFO, nhúng `craft-fonts`, nhãn build `ajs` (hiện trong `--version` và About: `0.18.0 (ajs)`).
- Kết quả: `dist-ajs\AJSPdfEditor-<ver>-windows-x64-portable.zip` + `.sha256`.

## Giấy phép

- Mã: MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`), giữ nguyên `NOTICE` gốc và thêm phần ghi chú của AJS ở đầu.
- Font đi kèm: SIL OFL 1.1 (`OFL-*.txt`); model OCR: CC-BY-SA-4.0 (`models\ATTRIBUTION.txt`); icon tài liệu: ISC AND (MIT OR Apache-2.0) (`LICENSE-document.txt`).
- Tên, wordmark và logo ArtCraft là nhãn hiệu của ArtCraft Team, đã gỡ khỏi bản này theo `docs/brand/LICENSE-brand.txt` của upstream.

## Quy định tiêu đề cửa sổ (mọi ứng dụng độc lập của AJS)

Bắt buộc từ lần phát hành tiếp theo của mỗi ứng dụng độc lập (APE, ajsCAD, …): cửa sổ chính có tiêu đề dạng

```
{tên app} | autolisp.vn
```

Khi đang mở một tài liệu, tên tài liệu đứng trước và nối bằng dấu gạch dài: `hop-dong.pdf — AJS PDF Editor | autolisp.vn` (dấu `•` sau tên tài liệu khi có thay đổi chưa lưu, như hiện nay). Ở APE, chuỗi này là hằng `WINDOW_TITLE` trong `crates/ui-egui/src/lib.rs`. Khi đồng bộ upstream, phải giữ thay đổi này (upstream ghi `— PdfCraft`).
