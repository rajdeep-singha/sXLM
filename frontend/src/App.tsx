import { lazy, Suspense } from 'react';
import { Routes, Route, useLocation, Link } from 'react-router-dom';
import Navbar from './components/Navbar';
import Dashboard from './pages/Dashboard';

// Each page loads on first visit, so the landing page does not ship every page's code.
const Stake = lazy(() => import('./pages/Stake'));
const Withdraw = lazy(() => import('./pages/Withdraw'));
const Lending = lazy(() => import('./pages/Lending'));
const Liquidity = lazy(() => import('./pages/Liquidity'));
const Governance = lazy(() => import('./pages/Governance'));
const Analytics = lazy(() => import('./pages/Analytics'));
const Docs = lazy(() => import('./pages/Docs'));
const Career = lazy(() => import('./pages/Career'));

function App() {
  const location = useLocation();
  const isHome = location.pathname === '/';
  const hideNav = ['/docs', '/career'].includes(location.pathname);

  return (
    <div className="flex flex-col bg-[#F5F5F5] min-h-screen">
      {!hideNav && <Navbar />}
      <main className={isHome || hideNav ? '' : 'pt-[60px]'}>
        <Suspense fallback={<div className="min-h-[60vh]" />}>
        <Routes>
          <Route path="/" element={<Dashboard />} />
          <Route path="/stake" element={<Stake />} />
          <Route path="/withdraw" element={<Withdraw />} />
          <Route path="/lending" element={<Lending />} />
          <Route path="/liquidity" element={<Liquidity />} />
          <Route path="/governance" element={<Governance />} />
          <Route path="/analytics" element={<Analytics />} />
          <Route path="/docs" element={<Docs />} />
          <Route path="/career" element={<Career />} />
          <Route path="*" element={<NotFound />} />
        </Routes>
        </Suspense>
      </main>
    </div>
  );
}

export default App;

function NotFound() {
  return (
    <div className="min-h-[60vh] flex flex-col items-center justify-center gap-4 px-6 text-center">
      <p className="text-sm text-black/40 uppercase tracking-wider">404</p>
      <h1 className="text-3xl font-medium text-black" style={{ letterSpacing: '-0.03em' }}>
        This page doesn't exist
      </h1>
      <p className="text-black/60 max-w-md">
        It may have moved, or it may be something StelloFi no longer does.
      </p>
      <Link to="/" className="text-black underline underline-offset-4">
        Back to the dashboard
      </Link>
    </div>
  );
}
