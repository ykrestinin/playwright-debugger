import { test, expect } from '@playwright/test';

// The page is set inline, so the example needs no network.
const html = `
  <h1>Todo</h1>
  <input placeholder="What needs to be done?" />
  <button>Add</button>
  <ul></ul>
  <script>
    const input = document.querySelector('input');
    document.querySelector('button').onclick = () => {
      const li = document.createElement('li');
      li.textContent = input.value;
      document.querySelector('ul').append(li);
      input.value = '';
    };
  </script>
`;

test.beforeEach(async ({ page }) => {
  await page.setContent(html);
});

test('shows the heading', async ({ page }) => {
  await expect(page.getByRole('heading', { name: 'Todo' })).toBeVisible();
});

test.describe('adding items', () => {
  test('adds one item', async ({ page }) => {
    await page.getByPlaceholder('What needs to be done?').fill('Buy milk');
    await page.getByRole('button', { name: 'Add' }).click();
    await expect(page.getByRole('listitem')).toHaveText(['Buy milk']);
  });

  test('adds two items', async ({ page }) => {
    const input = page.getByPlaceholder('What needs to be done?');
    for (const item of ['Buy milk', 'Walk the dog']) {
      await input.fill(item);
      await page.getByRole('button', { name: 'Add' }).click();
    }
    await expect(page.getByRole('listitem')).toHaveText(['Buy milk', 'Walk the dog']);
  });

  test('clears the input after adding', async ({ page }) => {
    const input = page.getByPlaceholder('What needs to be done?');
    await input.fill('Buy milk');
    await page.getByRole('button', { name: 'Add' }).click();
    await expect(input).toHaveValue('');
  });
});
