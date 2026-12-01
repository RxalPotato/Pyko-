/* Mac-style Python terminal.
 *
 * Python runs locally in the browser with Pyodide (/pyodide/), so learners can
 * try the code from each lesson without leaving the page. No server involved.
 */
(function () {
  'use strict';

  var root = document.querySelector('[data-terminal]');
  if (!root) return;

  var screen = root.querySelector('.term-screen');
  var body = root.querySelector('.term-body');
  var form = root.querySelector('.term-form');
  var input = root.querySelector('.term-input');
  var promptEl = root.querySelector('.term-prompt');
  var clearBtn = root.querySelector('.term-clear');

  var PROMPT = '>>>\u00a0';
  var CONT = '...\u00a0';

  var pyodide = null;
  var runFn = null;
  var loader = null;
  var buffer = [];
  var history = [];
  var historyAt = -1;
  var tail = null;

  var HELPER = [
    'import traceback',
    '',
    '_lingo_ns = {"__name__": "__main__"}',
    '',
    '# Returns the traceback text when the code fails, otherwise "".',
    'def _lingo_run(src):',
    '    try:',
    '        try:',
    '            compiled = compile(src, "<stdin>", "eval")',
    '        except SyntaxError:',
    '            exec(compile(src, "<stdin>", "exec"), _lingo_ns)',
    '        else:',
    '            value = eval(compiled, _lingo_ns)',
    '            if value is not None:',
    '                print(repr(value))',
    '    except SystemExit:',
    '        pass',
    '    except BaseException as exc:',
    '        tb = exc.__traceback__',
    '        while tb is not None and tb.tb_frame.f_code.co_filename != "<stdin>":',
    '            tb = tb.tb_next',
    '        return "".join(traceback.format_exception(type(exc), exc, tb))',
    '    return ""',
    ''
  ].join('\n');

  function scroll() {
    body.scrollTop = body.scrollHeight;
  }

  function addLine(text, cls) {
    var div = document.createElement('div');
    div.className = 'term-line' + (cls ? ' ' + cls : '');
    div.textContent = text;
    screen.appendChild(div);
    scroll();
    return div;
  }

  // Appends text that may arrive in chunks, keeping newlines.
  function write(text, cls) {
    if (!text) return;
    var parts = String(text).split('\n');
    for (var i = 0; i < parts.length; i++) {
      if (i > 0) tail = null;
      var part = parts[i];
      if (part === '' && i === parts.length - 1) break;
      if (!tail) tail = addLine('', cls);
      tail.textContent += part;
    }
    scroll();
  }

  function echo(text) {
    var row = document.createElement('div');
    row.className = 'term-line term-echo';
    var mark = document.createElement('span');
    mark.className = 'term-prompt';
    mark.textContent = promptEl.textContent;
    row.appendChild(mark);
    row.appendChild(document.createTextNode(text));
    screen.appendChild(row);
    tail = null;
    scroll();
  }

  function setPrompt(text) {
    promptEl.textContent = text;
  }

  function resetPrompt() {
    buffer = [];
    setPrompt(PROMPT);
  }

  function boot() {
    if (loader) return loader;
    loader = (async function () {
      addLine('กำลังโหลด Python 3 … (ครั้งแรกอาจใช้เวลาสักครู่)', 'term-muted');
      try {
        var mod = await import('/pyodide/pyodide.mjs');
        pyodide = await mod.loadPyodide({
          indexURL: '/pyodide/',
          stdin: function () {
            var answer = window.prompt('input()');
            return answer === null ? '' : answer;
          }
        });
        pyodide.setStdout({ batched: function (t) { write(t, 'term-out'); } });
        pyodide.setStderr({ batched: function (t) { write(t, 'term-err'); } });
        pyodide.runPython(HELPER);
        runFn = pyodide.globals.get('_lingo_run');
        addLine('Python ' + pyodide.version + ' พร้อมใช้งาน — ลองพิมพ์ print("สวัสดี") ดูสิ', 'term-muted');
        return true;
      } catch (error) {
        loader = null;
        addLine('โหลด Python ไม่สำเร็จ: ' + (error && error.message ? error.message : error), 'term-err');
        return false;
      }
    })();
    return loader;
  }

  async function execute(src) {
    var ready = await boot();
    if (!ready || !runFn) return;
    try {
      var failure = runFn(src);
      if (failure) {
        tail = null;
        write(failure, 'term-err');
      }
    } catch (error) {
      tail = null;
      write(String(error && error.message ? error.message : error) + '\n', 'term-err');
    }
    tail = null;
    scroll();
  }

  async function submit(raw) {
    var text = raw.replace(/\r/g, '');
    var trimmed = text.trim();

    if (!buffer.length) {
      if (trimmed === 'clear' || trimmed === 'cls') {
        screen.innerHTML = '';
        tail = null;
        return;
      }
      if (!trimmed) return;
    }

    echo(text);
    if (trimmed) {
      history.push(text);
      historyAt = history.length;
    }

    if (!buffer.length && /:\s*$/.test(text)) {
      buffer = [text];
      setPrompt(CONT);
      return;
    }

    if (buffer.length) {
      buffer.push(text);
      if (!text.trim()) {
        var block = buffer.join('\n');
        resetPrompt();
        await execute(block);
      }
      return;
    }

    await execute(text);
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault();
    var value = input.value;
    input.value = '';
    submit(value);
  });

  input.addEventListener('keydown', function (event) {
    if (event.key === 'Enter' && !event.shiftKey) {
      event.preventDefault();
      var typed = input.value;
      input.value = '';
      submit(typed);
      return;
    }
    if (event.key === 'ArrowUp') {
      if (!history.length) return;
      event.preventDefault();
      historyAt = Math.max(0, historyAt - 1);
      input.value = history[historyAt] || '';
      input.setSelectionRange(input.value.length, input.value.length);
    } else if (event.key === 'ArrowDown') {
      if (!history.length) return;
      event.preventDefault();
      historyAt = Math.min(history.length, historyAt + 1);
      input.value = history[historyAt] || '';
    } else if (event.key === 'l' && (event.ctrlKey || event.metaKey)) {
      event.preventDefault();
      screen.innerHTML = '';
      tail = null;
    }
  });

  if (clearBtn) {
    clearBtn.addEventListener('click', function () {
      screen.innerHTML = '';
      tail = null;
      resetPrompt();
      input.focus();
    });
  }

  root.addEventListener('click', function (event) {
    if (event.target.closest('button')) return;
    input.focus();
  });

  addLine('Python 3 (Pyodide) — เขียนโค้ดแล้วกด Enter เพื่อรัน', 'term-muted');
})();
