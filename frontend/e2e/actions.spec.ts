import { expect, test, type Browser, type Page } from '@playwright/test';

// Secondary actions: every form not already covered by the workflow suite.
const PASSWORD = process.env.E2E_PASSWORD ?? '';
const run = Date.now().toString(36);
const day = new Date(Date.now() + (400 + Math.floor(Math.random() * 300)) * 86_400_000).toISOString().slice(0, 10);

async function session(browser: Browser, email: string, password = PASSWORD): Promise<Page> {
  const page = await (await browser.newContext()).newPage();
  page.on('dialog', (d) => d.accept());
  await page.goto('/login');
  await page.getByLabel('Email').fill(email);
  await page.getByLabel('Password').fill(password);
  await page.getByRole('button', { name: 'Log in' }).click();
  await expect(page.getByRole('button', { name: 'Log out' })).toBeVisible();
  return page;
}
const card = (page: Page, name: string | RegExp) => page.locator('section.card').filter({ has: page.getByRole('heading', { name }) });
async function reveal(page: Page, name: string) {
  const box = page.locator('details').filter({ has: page.locator('summary', { hasText: name }) }).last();
  await box.locator('summary').first().click();
  return box;
}
const status = (page: Page) => page.locator('.page-head .badge');
const done = (scope: ReturnType<typeof card>) => expect(scope.getByRole('status').first()).toBeVisible();

async function report(page: Page, title: string) {
  await page.goto('/requests/new');
  await page.getByLabel('Category').selectOption({ label: 'Road damage' });
  await page.getByLabel('Title').fill(title);
  await page.getByLabel('What is wrong?').fill(`${title}: details.`);
  await page.getByLabel('Address').fill(`${Math.floor(Math.random() * 900)} Test Street`);
  await page.getByRole('button', { name: 'Submit request' }).click();
  await expect(status(page)).toHaveText('Submitted');
  return new URL(page.url()).pathname;
}

test.afterEach(async ({ browser }) => {
  for (const context of browser.contexts()) await context.close();
});

test('citizen edits and cancels; staff request information and mark a duplicate', async ({ browser }) => {
  const citizen = await session(browser, 'citizen2@riverton.example');
  const first = await report(citizen, `Cancel me ${run}`);
  const edit = card(citizen, 'Edit your request');
  await edit.getByLabel('Title').fill(`Cancel me edited ${run}`);
  await edit.getByRole('button', { name: 'Save changes' }).click();
  await expect(citizen.getByRole('heading', { level: 1 })).toContainText('edited');
  await citizen.getByRole('button', { name: 'Cancel request' }).click();
  await expect(status(citizen)).toHaveText('Cancelled');
  expect(first).toContain('/requests/');

  const second = await report(citizen, `Needs detail ${run}`);
  const staff = await session(browser, 'dispatcher@riverton.example');
  await staff.goto(second);
  const change = card(staff, 'Change status');
  await change.getByLabel('New status').selectOption('info_requested');
  await change.getByLabel('Note to resident').fill('Which side of the road?');
  await change.getByRole('button', { name: 'Update status' }).click();
  await expect(status(staff)).toHaveText('Info requested');
  await card(staff, 'Comments and updates').getByLabel('Comment').fill('Internal note');
  await card(staff, 'Comments and updates').getByLabel('Internal (hidden from the resident)').check();
  await card(staff, 'Comments and updates').getByRole('button', { name: 'Add comment' }).click();
  await expect(card(staff, 'Comments and updates').getByText('Internal note')).toBeVisible();
  const attach = await reveal(staff, 'Record an attachment reference');
  await attach.getByLabel('File name').fill('photo.jpg');
  await attach.getByLabel('Size in bytes').fill('1024');
  await attach.getByLabel('External storage key').fill(`k/${run}`);
  await attach.getByRole('button', { name: 'Add record' }).click();
  await expect(card(staff, 'Attachments').getByRole('cell', { name: 'photo.jpg' })).toBeVisible();

  const third = await report(citizen, `Copy ${run}`);
  await staff.goto(third);
  await card(staff, 'Change status').getByLabel('New status').selectOption('duplicate');
  const original = card(staff, 'Change status').getByLabel('Duplicate of');
  const value = await original.locator('option', { hasText: `Needs detail ${run}` }).getAttribute('value');
  await original.selectOption(value!);
  await card(staff, 'Change status').getByRole('button', { name: 'Update status' }).click();
  await expect(status(staff)).toHaveText('Duplicate');

  await citizen.goto(second);
  await expect(card(citizen, 'Comments and updates').getByText('Internal note')).toHaveCount(0);
});

test('equipment, failed inspection, rework and reopening', async ({ browser }) => {
  const citizen = await session(browser, 'citizen@riverton.example');
  const url = await report(citizen, `Rework ${run}`);
  const staff = await session(browser, 'dispatcher@riverton.example');
  await staff.goto(url);
  await card(staff, 'Change status').getByLabel('New status').selectOption('approved');
  await card(staff, 'Change status').getByRole('button', { name: 'Update status' }).click();
  await expect(status(staff)).toHaveText('Approved');

  const manager = await session(browser, 'manager.roads@riverton.example');
  await manager.goto(url);
  await manager.getByRole('link', { name: 'Create work order' }).click();
  await manager.getByLabel('Planned start').fill(`${day}T09:00`);
  await manager.getByLabel('Planned end').fill(`${day}T11:00`);
  await manager.getByRole('button', { name: 'Create work order' }).click();
  await expect(status(manager)).toHaveText('Draft');
  const order = new URL(manager.url()).pathname;
  const plan = card(manager, 'Plan');
  await plan.getByLabel('Estimated cost').fill('120');
  await plan.getByRole('button', { name: 'Save plan' }).click();
  await expect(card(manager, 'Costs').getByText('120.00').first()).toBeVisible();
  await manager.getByRole('button', { name: 'Schedule', exact: true }).click();
  await expect(status(manager)).toHaveText('Scheduled');
  const book = await reveal(manager, 'Book equipment');
  await book.getByLabel('Equipment').selectOption({ index: 1 });
  await book.getByRole('button', { name: 'Book equipment' }).click();
  await expect(book.getByRole('status')).toBeVisible();
  const need = await reveal(manager, 'Set planned quantity');
  await need.getByLabel('Material').selectOption({ index: 1 });
  await need.getByLabel('Planned quantity').fill('2');
  await need.getByRole('button', { name: 'Save requirement' }).click();
  await expect(card(manager, 'Materials').getByRole('cell', { name: '2 bag' })).toBeVisible();
  const assign = await reveal(manager, 'Assign crew or worker');
  await assign.getByLabel('Worker', { exact: true }).selectOption({ label: 'Wajiha Worker' });
  await assign.getByRole('button', { name: 'Assign', exact: true }).click();
  await expect(card(manager, 'Assignments').getByRole('cell', { name: /Wajiha/ })).toBeVisible();
  await manager.getByRole('button', { name: 'Start work' }).click();
  await expect(status(manager)).toHaveText('In progress');
  await manager.getByRole('button', { name: 'Put on hold' }).click();
  await expect(status(manager)).toHaveText('On hold');
  await manager.getByRole('button', { name: 'Resume work' }).click();
  const submit = async () => {
    await card(manager, 'Submit completion').getByLabel('Completion notes').fill('Done.');
    await card(manager, 'Submit completion').getByRole('button', { name: 'Submit for review' }).click();
    await expect(status(manager)).toHaveText('Pending inspection');
  };
  await submit();

  // First review: failed inspection sends the work back.
  await staff.goto(order);
  const schedule = await reveal(staff, 'Schedule an inspection');
  await schedule.getByLabel('Inspector').selectOption({ label: 'Iqra Inspector' });
  await schedule.getByLabel('Date and time').fill(`${day}T12:00`);
  await schedule.getByRole('button', { name: 'Schedule inspection' }).click();
  const link = card(staff, 'Inspections and defects').getByRole('link', { name: /Inspection/ });
  const inspectionUrl = (await link.getAttribute('href'))!;
  const inspector = await session(browser, 'inspector@riverton.example');
  await inspector.goto(inspectionUrl);
  await inspector.getByLabel('Work matches the scope', { exact: true }).selectOption('fail');
  await inspector.getByLabel('Site is safe and clean', { exact: true }).selectOption('pass');
  await inspector.getByLabel('Summary').fill('Surface uneven.');
  await inspector.getByLabel('Defect found (optional)').fill('Uneven surface');
  await inspector.getByRole('button', { name: 'Submit results' }).click();
  await expect(status(inspector)).toHaveText('Failed');
  await expect(card(inspector, 'Defects').getByRole('cell', { name: 'Uneven surface' })).toBeVisible();

  // Second review: schedule then cancel, send back manually, pass, approve.
  await manager.goto(order);
  await expect(status(manager)).toHaveText('Rework');
  await manager.getByRole('button', { name: 'Resume work' }).click();
  await submit();
  const back = await reveal(manager, 'Send back for rework');
  await back.getByLabel('Reason').fill('Edges not sealed.');
  await back.getByRole('button', { name: 'Request rework' }).click();
  await expect(status(manager)).toHaveText('Rework');
  await manager.getByRole('button', { name: 'Resume work' }).click();
  await submit();
  await staff.goto(order);
  const again = await reveal(staff, 'Schedule an inspection');
  await again.getByLabel('Inspector').selectOption({ label: 'Iqra Inspector' });
  await again.getByLabel('Date and time').fill(`${day}T15:00`);
  await again.getByRole('button', { name: 'Schedule inspection' }).click();
  const links = card(staff, 'Inspections and defects').locator('p', { hasText: 'Scheduled' }).getByRole('link');
  const secondUrl = (await links.getAttribute('href'))!;
  await staff.goto(secondUrl);
  await staff.getByRole('button', { name: 'Cancel inspection' }).click();
  await expect(status(staff)).toHaveText('Cancelled');
  await staff.goto(order);
  const third = await reveal(staff, 'Schedule an inspection');
  await third.getByLabel('Inspector').selectOption({ label: 'Iqra Inspector' });
  await third.getByLabel('Date and time').fill(`${day}T16:00`);
  await third.getByRole('button', { name: 'Schedule inspection' }).click();
  const lastUrl = (await card(staff, 'Inspections and defects').locator('p', { hasText: 'Scheduled' }).getByRole('link').getAttribute('href'))!;
  await inspector.goto(lastUrl);
  await inspector.getByLabel('Work matches the scope', { exact: true }).selectOption('pass');
  await inspector.getByLabel('Site is safe and clean', { exact: true }).selectOption('pass');
  await inspector.getByLabel('Summary').fill('Fixed.');
  await inspector.getByRole('button', { name: 'Submit results' }).click();
  await expect(status(inspector)).toHaveText('Passed');
  await manager.goto(order);
  await manager.getByRole('button', { name: 'Approve and complete' }).click();
  await expect(status(manager)).toHaveText('Completed');

  await citizen.goto(url);
  const confirm = card(citizen, 'Is the problem fixed?');
  await confirm.getByLabel('Outcome').selectOption('reopen');
  await confirm.getByLabel('Comment').fill('Still broken at the corner.');
  await confirm.getByRole('button', { name: 'Send response' }).click();
  await expect(status(citizen)).toHaveText('Under review');
});

test('administration, workforce, resources, finance, announcements and account', async ({ browser }) => {
  const admin = await session(browser, 'admin@riverton.example');
  await admin.goto('/admin');
  const profile = card(admin, 'Municipality profile');
  await profile.getByRole('button', { name: 'Save settings' }).click();
  await done(profile);
  const escalate = await reveal(admin, 'Escalate overdue requests now');
  await escalate.getByRole('button', { name: 'Run escalation' }).click();
  await expect(escalate.getByRole('status')).toBeVisible();
  const category = await reveal(admin, 'New category');
  await category.getByLabel('Code').fill(`C${run}`.toUpperCase());
  await category.getByLabel('Name').fill(`Cat ${run}`);
  await category.getByLabel('Department').selectOption({ label: 'Roads and Drainage' });
  await category.getByLabel('Default priority').selectOption('low');
  await category.getByLabel('Response SLA (hours)').fill('10');
  await category.getByLabel('Resolution SLA (hours)').fill('20');
  await category.getByRole('button', { name: 'Create category' }).click();
  const row = card(admin, 'Service categories').getByRole('row', { name: new RegExp(`Cat ${run}`) });
  await row.getByRole('button', { name: 'Deactivate' }).click();
  await expect(row.getByRole('button', { name: 'Activate' })).toBeVisible();
  const area = await reveal(admin, 'New coverage area');
  await area.getByLabel('Name').fill(`Area ${run}`);
  await area.getByLabel('Department').selectOption({ label: 'Roads and Drainage' });
  for (const [name, v] of [['Min lat', '31'], ['Max lat', '32'], ['Min lng', '74'], ['Max lng', '75']]) await area.getByLabel(name!).fill(v!);
  await area.getByRole('button', { name: 'Create area' }).click();
  const areaRow = card(admin, 'Coverage areas').getByRole('row', { name: new RegExp(`Area ${run}`) });
  await areaRow.getByRole('button', { name: 'Delete' }).click();
  await expect(areaRow).toHaveCount(0);

  const email = `staff.${run}@example.com`;
  const created = await reveal(admin, 'New staff account');
  await created.getByLabel('Full name').fill(`Temp ${run}`);
  await created.getByLabel('Email').fill(email);
  await created.getByLabel('Initial password').fill('temporary-pass-1');
  await created.getByLabel('Role').selectOption('field_worker');
  await created.getByLabel('Department').selectOption({ label: 'Roads and Drainage' });
  await created.getByRole('button', { name: 'Create user' }).click();
  await expect(created.getByRole('status')).toBeVisible();
  await card(admin, 'Users').getByLabel('Search').fill(email);
  const person = card(admin, 'Users').getByRole('row', { name: new RegExp(run) });
  await person.getByRole('button', { name: 'Edit' }).click();
  await admin.getByRole('button', { name: 'Save user' }).click();
  await expect(card(admin, 'Users').getByRole('status').first()).toBeVisible();

  await admin.goto('/workforce');
  const crew = await reveal(admin, 'New crew');
  await crew.getByLabel('Name').fill(`Crew ${run}`);
  await crew.getByLabel('Department').selectOption({ label: 'Roads and Drainage' });
  await crew.getByRole('button', { name: 'Create crew' }).click();
  const members = await reveal(admin, `Edit members of Crew ${run}`);
  await members.getByLabel(`Temp ${run}`).first().check();
  await members.getByRole('button', { name: 'Save members' }).click();
  await expect(members.getByRole('status')).toBeVisible();
  await card(admin, 'Staff').getByLabel('Role').selectOption('field_worker');
  await card(admin, 'Staff').getByRole('link', { name: `Temp ${run}` }).click();
  const staffProfile = await reveal(admin, 'Profile');
  await staffProfile.getByLabel('Job title').fill('Technician');
  await staffProfile.getByLabel('Hourly rate').fill('12.50');
  await staffProfile.getByRole('button', { name: 'Save profile' }).click();
  await expect(admin.getByText('12.50', { exact: true })).toBeVisible();
  const off = await reveal(admin, 'Time off');
  await off.getByLabel('From').fill(`${day}T09:00`);
  await off.getByLabel('To', { exact: true }).fill(`${day}T17:00`);
  await off.getByLabel('Reason').fill('Training');
  await off.getByRole('button', { name: 'Add time off' }).click();
  await expect(admin.getByText(/Training/)).toBeVisible();

  await admin.goto('/resources');
  const material = await reveal(admin, 'Add material');
  await material.getByLabel('SKU').fill(`M-${run}`);
  await material.getByLabel('Name').fill(`Gravel ${run}`);
  await material.getByLabel('Unit', { exact: true }).fill('ton');
  await material.getByLabel('Unit cost').fill('9');
  await material.getByLabel('Opening stock').fill('5');
  await material.getByRole('button', { name: 'Add material' }).click();
  const stock = card(admin, 'Materials').getByRole('row', { name: new RegExp(`M-${run}`) });
  await stock.locator('summary').click();
  await stock.getByLabel('Add to stock').fill('5');
  await stock.getByRole('button', { name: 'Update' }).click();
  await expect(stock.getByRole('cell', { name: '10 ton' })).toBeVisible();
  await card(admin, 'Equipment').getByRole('button', { name: 'View' }).first().click();
  const log = await reveal(admin, 'Log maintenance');
  await log.getByLabel('Date').fill('2026-01-15');
  await log.getByLabel('Work done').fill(`Service ${run}`);
  await log.getByLabel('Cost').fill('15');
  await log.getByRole('button', { name: 'Log maintenance' }).click();
  await expect(admin.getByRole('cell', { name: `Service ${run}` })).toBeVisible();
  const state = await reveal(admin, 'Change status');
  await state.getByRole('button', { name: 'Save status' }).click();
  await expect(state.getByRole('status')).toBeVisible();

  await admin.goto('/finance');
  const budget = await reveal(admin, 'Set a budget');
  await budget.getByLabel('Department').selectOption({ label: 'Sanitation and Parks' });
  await budget.getByLabel('Allocation').fill('750000');
  await budget.getByRole('button', { name: 'Save budget' }).click();
  await expect(card(admin, 'Department budgets').getByRole('cell', { name: '750,000.00' }).first()).toBeVisible();
  const spend = await reveal(admin, 'Record expenditure');
  await spend.getByLabel('Department').selectOption({ label: 'Sanitation and Parks' });
  await spend.getByLabel('Category').last().selectOption('contractor');
  await spend.getByLabel('Amount').fill('42.10');
  await spend.getByLabel('Description').fill(`Hire ${run}`);
  await spend.getByRole('button', { name: 'Record' }).click();
  await expect(card(admin, 'Expenditures').getByRole('cell', { name: `Hire ${run}` })).toBeVisible();

  await admin.goto('/notifications');
  const news = await reveal(admin, 'Publish an announcement');
  await news.getByLabel('Department').selectOption({ label: 'Roads and Drainage' });
  await news.getByLabel('Title').fill(`Notice ${run}`);
  await news.getByLabel('Message').fill('Road works this week.');
  await news.getByRole('button', { name: 'Publish' }).click();
  await expect(card(admin, 'Department announcements').getByText(`Notice ${run}`)).toBeVisible();
  await admin.getByRole('button', { name: 'Mark all read' }).click();

  const temp = await session(browser, email, 'temporary-pass-1');
  await temp.goto('/profile');
  await card(temp, 'Profile').getByLabel('Phone').fill('123456');
  await card(temp, 'Profile').getByRole('button', { name: 'Save profile' }).click();
  await done(card(temp, 'Profile'));
  const password = card(temp, 'Change password');
  await password.getByLabel('Current password').fill('temporary-pass-1');
  await password.getByLabel('New password').fill('temporary-pass-2');
  await password.getByRole('button', { name: 'Change password' }).click();
  await done(password);
  await temp.goto('/requests');
  await expect(temp.getByRole('heading', { name: 'Service requests' })).toBeVisible();

  const platform = await session(browser, 'platform@civicflow.example');
  await platform.goto('/admin');
  const town = await reveal(platform, 'New municipality');
  await town.getByLabel('Code').fill(`T${run}`.toUpperCase());
  await town.getByLabel('Name').fill(`Town ${run}`);
  await town.getByLabel('Contact email').fill('town@example.com');
  await town.getByRole('button', { name: 'Create municipality' }).click();
  await expect(card(platform, 'Municipalities').getByRole('cell', { name: `Town ${run}` })).toBeVisible();
});
