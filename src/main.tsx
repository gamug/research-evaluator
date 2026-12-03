import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import App from './App';
import ReportPage from './report/ReportPage';
import './index.css';

const root = document.getElementById('root');
if (!root) throw new Error('The #root element is missing from index.html');

// The hidden window that the PDF export prints shows only the report.
const isReport = new URLSearchParams(window.location.search).has('report');

createRoot(root).render(<StrictMode>{isReport ? <ReportPage /> : <App />}</StrictMode>);
