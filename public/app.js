document.querySelectorAll('.answers input').forEach(input => input.addEventListener('change', () => {
  const group = input.closest('.answers');
  if (!group) return;
  group.querySelectorAll('label').forEach(label => label.classList.toggle('selected', label.querySelector('input').checked));
}));

// Number keys pick an answer, but only when a single question is on screen.
document.addEventListener('keydown', event => {
  if (event.target.closest('input, textarea, select')) return;
  const groups = document.querySelectorAll('.answers');
  if (groups.length !== 1) return;
  const n = Number(event.key);
  const items = groups[0].querySelectorAll('input[value]');
  if (n && n <= items.length) {
    const item = items[n - 1];
    if (item) {
      item.checked = true;
      item.dispatchEvent(new Event('change'));
    }
  }
});
