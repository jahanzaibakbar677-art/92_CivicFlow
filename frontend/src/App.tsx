import { BrowserRouter, Link, Route, Routes } from 'react-router';
import type { Permission } from './api/types';
import { RequireAuth, RequirePermission } from './auth/guards';
import { Layout } from './components/Layout';
import { Admin } from './pages/Admin';
import { Analytics } from './pages/Analytics';
import { Audit } from './pages/Audit';
import { Login, Register } from './pages/AuthPages';
import { Dashboard } from './pages/Dashboard';
import { Finance } from './pages/Finance';
import { InspectionDetailPage, Inspections } from './pages/Inspections';
import { Notifications } from './pages/Notifications';
import { Profile } from './pages/Profile';
import { RequestDetailPage } from './pages/RequestDetail';
import { NewRequest, Requests } from './pages/Requests';
import { Resources } from './pages/Resources';
import { WorkOrderDetailPage } from './pages/WorkOrderDetail';
import { NewWorkOrder, WorkOrders } from './pages/WorkOrders';
import { StaffDetailPage, Workforce } from './pages/Workforce';

const guard = (...any: Permission[]) => <RequirePermission any={any} />;

export function App() {
  return (
    <BrowserRouter>
      <Routes>
        <Route path="/login" element={<Login />} />
        <Route path="/register" element={<Register />} />
        <Route element={<RequireAuth />}>
          <Route element={<Layout />}>
            <Route index element={<Dashboard />} />
            <Route element={guard('view_requests')}>
              <Route path="requests" element={<Requests />} />
              <Route path="requests/:id" element={<RequestDetailPage />} />
            </Route>
            <Route element={guard('create_request')}>
              <Route path="requests/new" element={<NewRequest />} />
            </Route>
            <Route element={guard('view_work_orders')}>
              <Route path="work-orders" element={<WorkOrders />} />
              <Route path="work-orders/:id" element={<WorkOrderDetailPage />} />
            </Route>
            <Route element={guard('manage_work_orders')}>
              <Route path="work-orders/new" element={<NewWorkOrder />} />
            </Route>
            <Route element={guard('view_inspections')}>
              <Route path="inspections" element={<Inspections />} />
              <Route path="inspections/:id" element={<InspectionDetailPage />} />
            </Route>
            <Route element={guard('view_staff')}>
              <Route path="workforce" element={<Workforce />} />
            </Route>
            <Route path="staff/:id" element={<StaffDetailPage />} />
            <Route element={guard('view_resources')}>
              <Route path="resources" element={<Resources />} />
            </Route>
            <Route element={guard('view_finance')}>
              <Route path="finance" element={<Finance />} />
            </Route>
            <Route element={guard('view_analytics')}>
              <Route path="analytics" element={<Analytics />} />
            </Route>
            <Route element={guard('view_audit')}>
              <Route path="audit" element={<Audit />} />
            </Route>
            <Route element={guard('manage_municipalities', 'manage_admin_settings', 'manage_departments', 'manage_users')}>
              <Route path="admin" element={<Admin />} />
            </Route>
            <Route path="notifications" element={<Notifications />} />
            <Route path="profile" element={<Profile />} />
            <Route path="*" element={<p>Page not found. <Link to="/">Back to the dashboard</Link></p>} />
          </Route>
        </Route>
      </Routes>
    </BrowserRouter>
  );
}
