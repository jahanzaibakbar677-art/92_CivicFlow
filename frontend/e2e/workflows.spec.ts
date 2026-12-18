import { expect, test, type Browser, type Page } from '@playwright/test';

const API = process.env.VITE_API_URL ?? 'http://127.0.0.1:8080/api/v1';
const PASSWORD = process.env.E2E_PASSWORD ?? '';
const run = Date.now().toString(36);
const citizen = `resident.${run}@example.com`;
const title = `Broken kerb ${run}`;
// A random day well ahead, so reruns do not double-book the same worker.
const day = new Date(Date.now() + (3 + Math.floor(Math.random() * 300)) * 86_400_000).toISOString().slice(0, 10);

let requestUrl = '';
let workOrderUrl = '';
const pageErrors: string[] = [];

async function session(browser: Browser, email: string, password = PASSWORD): Promise<Page> {
  const page = await (await browser.newContext()).newPage();
  page.on('pageerror', (e) => pageErrors.push(e.message));
  await page.goto('/login');
  await page.getByLabel('Email').fill(email);
  await page.getByLabel('Password').fill(password);
  await page.getByRole('button', { name: 'Log in' }).click();
  await expect(page.getByRole('button', { name: 'Log out' })).toBeVisible();
  return page;
}
const card = (page: Page, name: string | RegExp) =>
  page.locator('section.card').filter({ has: page.getByRole('heading', { name }) });
async function reveal(page: Page, name: string) {
  const box = page.locator('details').filter({ has: page.locator('summary', { hasText: name }) });
  await box.locator('summary').click();
  return box;
}
const status = (page: Page) => page.locator('.page-head .badge');

test.describe.configure({ mode: 'serial' });
test.afterEach(async ({ browser }) => {
  for (const context of browser.contexts()) await context.close();
});
test.beforeAll(() => expect(PASSWORD, 'set E2E_PASSWORD to the SEED_PASSWORD').not.toBe(''));

test('1. citizen registers and submits a request', async ({ page }) => {
  page.on('pageerror', (e) => pageErrors.push(e.message));
  await page.goto('/register');
  await page.getByLabel('Municipality').selectOption('RIVERTON');
  await page.getByLabel('Full name').fill('Rida Resident');
  await page.getByLabel('Email').fill(citizen);
  await page.getByLabel('Password').fill(PASSWORD);
  await page.getByRole('button', { name: 'Register' }).click();
  await expect(page.getByRole('heading', { name: 'My city services' })).toBeVisible();

  await page.getByRole('link', { name: 'Report a problem' }).click();
  await page.getByLabel('Category').selectOption({ label: 'Road damage' });
  await page.getByLabel('Title').fill(title);
  await page.getByLabel('What is wrong?').fill('The kerb has collapsed into the road.');
  await page.getByLabel('Address').fill('22 Canal Road');
  await page.getByLabel('Latitude (optional)').fill('31.531');
  await page.getByLabel('Longitude (optional)').fill('74.351');
  await page.getByRole('button', { name: 'Submit request' }).click();
  await expect(page.getByRole('heading', { level: 1 })).toContainText(title);
  await expect(status(page)).toHaveText('Submitted');
  requestUrl = new URL(page.url()).pathname;
});

test('2. dispatcher triages, assigns a department and approves', async ({ browser }) => {
  const page = await session(browser, 'dispatcher@riverton.example');
  await page.goto('/requests?status=submitted');
  await page.getByRole('link', { name: new RegExp(title) }).click();
  const triage = card(page, 'Triage');
  await triage.getByLabel('Priority').selectOption('high');
  await triage.getByLabel('Assign department').selectOption({ label: 'Roads and Drainage' });
  await triage.getByRole('button', { name: 'Save triage' }).click();
  await expect(status(page)).toHaveText('Under review');
  const change = card(page, 'Change status');
  await change.getByLabel('New status').selectOption('approved');
  await change.getByRole('button', { name: 'Update status' }).click();
  await expect(status(page)).toHaveText('Approved');
});

test('3. department manager creates, schedules and staffs a work order', async ({ browser }) => {
  const page = await session(browser, 'manager.roads@riverton.example');
  await page.goto(requestUrl);
  await page.getByRole('link', { name: 'Create work order' }).click();
  await page.getByLabel('Estimated cost').fill('300');
  await page.getByLabel('Planned start').fill(`${day}T09:00`);
  await page.getByLabel('Planned end').fill(`${day}T13:00`);
  await page.getByRole('button', { name: 'Create work order' }).click();
  await expect(status(page)).toHaveText('Draft');
  workOrderUrl = new URL(page.url()).pathname;

  await page.getByRole('button', { name: 'Schedule', exact: true }).click();
  await expect(status(page)).toHaveText('Scheduled');
  const task = await reveal(page, 'Add task');
  await task.getByLabel('Title').fill('Reset kerb stones');
  await task.getByLabel('Assign to').selectOption({ label: 'Waqas Worker' });
  await task.getByLabel('Estimated minutes').fill('120');
  await task.getByRole('button', { name: 'Add task' }).click();
  await expect(card(page, 'Tasks').getByText('Reset kerb stones', { exact: true })).toBeVisible();
  const assign = await reveal(page, 'Assign crew or worker');
  await assign.getByLabel('Worker', { exact: true }).selectOption({ label: 'Waqas Worker' });
  await assign.getByRole('button', { name: 'Assign', exact: true }).click();
  await expect(card(page, 'Assignments').getByRole('cell', { name: /Waqas Worker/ })).toBeVisible();
});

test('4. field worker records progress, usage and completion', async ({ browser }) => {
  const page = await session(browser, 'worker@riverton.example');
  await expect(page.getByRole('heading', { name: 'My work' })).toBeVisible();
  await page.goto(workOrderUrl);
  await page.getByRole('button', { name: 'Start work' }).click();
  await expect(status(page)).toHaveText('In progress');

  const task = await reveal(page, 'Update "Reset kerb stones"');
  await task.getByLabel('Status').selectOption('done');
  await task.getByLabel('Progress %').fill('100');
  await task.getByLabel('Minutes worked now').fill('90');
  await task.getByRole('button', { name: 'Save progress' }).click();
  await expect(card(page, 'Tasks').getByText('90 of 120 min')).toBeVisible();

  const log = card(page, 'Progress log');
  await log.getByLabel('Progress note').fill('Kerb reset and mortared.');
  await log.getByRole('button', { name: 'Add note' }).click();
  await expect(log.getByRole('listitem').filter({ hasText: 'Kerb reset and mortared.' })).toBeVisible();

  const usage = await reveal(page, 'Record material used');
  const asphalt = usage.getByLabel('Material').locator('option', { hasText: 'Cold mix asphalt' });
  await usage.getByLabel('Material').selectOption((await asphalt.getAttribute('value'))!);
  await usage.getByLabel('Quantity').fill('3');
  await usage.getByRole('button', { name: 'Record usage' }).click();
  await expect(card(page, 'Materials').getByRole('cell', { name: '3 bag' })).toBeVisible();

  const done = card(page, 'Submit completion');
  await done.getByLabel('Completion notes').fill('Kerb rebuilt; area swept.');
  await done.getByRole('button', { name: 'Submit for review' }).click();
  await expect(status(page)).toHaveText('Pending inspection');
});

test('5. inspector records a passed inspection', async ({ browser }) => {
  // Department managers cannot list inspectors (API limitation), so the dispatcher schedules.
  const departmentView = await session(browser, 'manager.roads@riverton.example');
  await departmentView.goto(workOrderUrl);
  await expect(departmentView.getByText('No inspectors are visible to your account.')).toBeVisible();
  const dispatcher = await session(browser, 'dispatcher@riverton.example');
  await dispatcher.goto(workOrderUrl);
  const schedule = await reveal(dispatcher, 'Schedule an inspection');
  await schedule.getByLabel('Inspector').selectOption({ label: 'Iqra Inspector' });
  await schedule.getByLabel('Date and time').fill(`${day}T14:00`);
  await schedule.getByRole('button', { name: 'Schedule inspection' }).click();
  const link = card(dispatcher, 'Inspections and defects').getByRole('link', { name: /Inspection/ });
  await expect(link).toBeVisible();
  const inspectionUrl = (await link.getAttribute('href'))!;

  const page = await session(browser, 'inspector@riverton.example');
  await page.goto(inspectionUrl);
  await page.getByLabel('Work matches the scope', { exact: true }).selectOption('pass');
  await page.getByLabel('Site is safe and clean', { exact: true }).selectOption('pass');
  await page.getByLabel('Summary').fill('Good workmanship.');
  await page.getByRole('button', { name: 'Submit results' }).click();
  await expect(status(page)).toHaveText('Passed');
});

test('6. manager approves completion', async ({ browser }) => {
  const page = await session(browser, 'manager.roads@riverton.example');
  await page.goto(workOrderUrl);
  await page.getByRole('button', { name: 'Approve and complete' }).click();
  await expect(status(page)).toHaveText('Completed');
  await page.goto(requestUrl);
  await expect(status(page)).toHaveText('Resolved');
});

test('7. citizen sees updates, confirms and rates', async ({ browser }) => {
  const page = await session(browser, citizen);
  await page.goto('/notifications');
  await expect(page.getByRole('cell').first()).toBeVisible();
  await page.goto(requestUrl);
  await expect(card(page, 'Status history').getByText('work completed; please confirm')).toBeVisible();
  const comments = card(page, 'Comments and updates');
  await comments.getByLabel('Comment').fill('Looks great, thank you.');
  await comments.getByRole('button', { name: 'Add comment' }).click();
  await expect(comments.getByRole('listitem').filter({ hasText: 'Looks great, thank you.' })).toBeVisible();
  const confirm = card(page, 'Is the problem fixed?');
  await confirm.getByLabel('Outcome').selectOption('confirm');
  await confirm.getByLabel('Satisfaction (1 to 5)').fill('5');
  await confirm.getByRole('button', { name: 'Send response' }).click();
  await expect(status(page)).toHaveText('Closed');
  await expect(page.getByText('Resident rating:')).toBeVisible();
});

test('8. administrators and auditor view analytics, budgets and audit', async ({ browser }) => {
  const admin = await session(browser, 'admin@riverton.example');
  await admin.goto('/analytics');
  await expect(card(admin, 'Requests by status').getByRole('cell', { name: 'Closed' })).toBeVisible();
  await expect(card(admin, 'Budget this year').getByRole('cell', { name: 'Roads and Drainage' })).toBeVisible();
  await admin.goto('/finance');
  await expect(card(admin, 'Expenditures').getByRole('cell', { name: 'Material', exact: true }).first()).toBeVisible();

  const auditor = await session(browser, 'auditor@riverton.example');
  await auditor.goto('/audit');
  await expect(auditor.getByRole('cell', { name: 'request.triaged' }).first()).toBeVisible();
  await auditor.goto(workOrderUrl);
  await expect(status(auditor)).toHaveText('Completed');
  await expect(auditor.getByRole('button', { name: /Add|Save|Approve|Schedule/ })).toHaveCount(0);
});

test('9. unauthorised users cannot reach restricted records', async ({ browser, request }) => {
  for (const email of ['citizen2@riverton.example', 'admin@lakeside.example']) {
    const page = await session(browser, email);
    await page.goto(requestUrl);
    await expect(page.getByRole('alert')).toContainText('not found');
    await expect(page.getByText(title)).toHaveCount(0);
  }
  const utilities = await session(browser, 'manager.utilities@riverton.example');
  await utilities.goto(workOrderUrl);
  await expect(utilities.getByRole('alert')).toContainText('not found');

  const resident = await session(browser, citizen);
  await resident.goto('/audit');
  await expect(resident.getByRole('alert')).toContainText('does not have access');

  // The API itself refuses, whatever the interface shows.
  const token = await request.post(`${API}/auth/login`, { data: { email: citizen, password: PASSWORD } });
  const headers = { Authorization: `Bearer ${(await token.json()).access_token}` };
  for (const path of ['users', 'audit-logs', 'budgets', 'work-orders']) {
    expect((await request.get(`${API}/${path}`, { headers })).status(), path).toBe(403);
  }
});

test('extras: administration, workforce, resources and platform tenant switch', async ({ browser }) => {
  const admin = await session(browser, 'admin@riverton.example');
  await admin.goto('/admin');
  const dept = await reveal(admin, 'New department');
  await dept.getByLabel('Code').fill(`D${run}`.toUpperCase());
  await dept.getByLabel('Name').fill(`Dept ${run}`);
  await dept.getByRole('button', { name: 'Create department' }).click();
  await expect(card(admin, 'Departments').getByRole('cell', { name: `Dept ${run}` })).toBeVisible();

  await admin.goto('/workforce');
  await admin.getByRole('link', { name: 'Wajiha Worker' }).first().click();
  const time = await reveal(admin, 'Weekly shifts');
  await time.getByRole('button', { name: 'Replace shifts' }).click();
  await expect(time.getByRole('status')).toBeVisible();

  await admin.goto('/resources');
  const add = await reveal(admin, 'Add equipment');
  await add.getByLabel('Asset tag').fill(`EQ-${run}`);
  await add.getByLabel('Name').fill('Generator');
  await add.getByLabel('Kind').fill('generator');
  await add.getByLabel('Department').selectOption({ label: 'Roads and Drainage' });
  await add.getByRole('button', { name: 'Add equipment' }).click();
  await expect(card(admin, 'Equipment').getByRole('cell', { name: `EQ-${run}` })).toBeVisible();

  const platform = await session(browser, 'platform@civicflow.example');
  await platform.getByLabel('Municipality').selectOption({ label: 'Lakeside Town' });
  await platform.goto('/requests');
  await expect(platform.getByText(title)).toHaveCount(0);
  await expect(platform.getByRole('link', { name: /Deep pothole/ })).toBeVisible();
});

test('every role dashboard loads without errors, and the layout fits a phone', async ({ browser }) => {
  const roles = ['platform@civicflow', 'admin@riverton', 'manager.roads@riverton', 'dispatcher@riverton', 'worker@riverton', 'inspector@riverton', 'citizen@riverton', 'auditor@riverton'];
  for (const who of roles) {
    const page = await session(browser, `${who}.example`);
    await page.waitForLoadState('networkidle');
    await expect(page.getByRole('alert'), who).toHaveCount(0);
    await page.setViewportSize({ width: 375, height: 740 });
    expect(await page.evaluate(() => document.documentElement.scrollWidth), who).toBeLessThanOrEqual(375);
    await page.screenshot({ path: `test-results/dashboard-${who.split('@')[0]}.png` });
    await page.context().close();
  }
  expect(pageErrors).toEqual([]);
});
