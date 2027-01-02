(function () {
  'use strict';

  var API_URL = '/prod-api/dnsr1/public/domains';

  var FILING_LABELS = {
    0: { text: '已备案', cls: 'pd-filing-corp' },
    1: { text: '未备案', cls: 'pd-filing-none' },
    2: { text: '阿里云企业备案', cls: 'pd-filing-corp' },
    3: { text: '阿里云个人备案', cls: 'pd-filing-pers' },
    4: { text: '腾讯云企业备案', cls: 'pd-filing-corp' },
    5: { text: '腾讯云个人备案', cls: 'pd-filing-pers' }
  };

  function esc(val) {
    return String(val == null ? '' : val)
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;')
      .replace(/'/g, '&#39;');
  }

  function weightRank(raw) {
    if (raw == null) return -999;
    var s = String(raw).trim();
    if (!s) return -999;
    if (s === '-0') return -0.5;
    var n = Number(s);
    return isNaN(n) ? -999 : n;
  }

  function weightBadge(raw) {
    var s = raw == null ? '' : String(raw).trim();
    if (!s) return '';
    var cls = 'pd-w-zero';
    if (s === '-0') {
      cls = 'pd-w-warn';
    } else if (s.charAt(0) === '-') {
      cls = 'pd-w-neg';
    } else {
      var n = Number(s);
      if (n >= 4) cls = 'pd-w-high';
      else if (n >= 1) cls = 'pd-w-mid';
      else cls = 'pd-w-zero';
    }
    return '<span class="pd-weight-badge ' + cls + '">权 ' + esc(s) + '</span>';
  }

  function filingInfo(item) {
    var type = typeof item === 'object' && item !== null ? item.filingType : item;
    var base = FILING_LABELS[Number(type)] || FILING_LABELS[1];
    if (typeof item === 'object' && item !== null && item.filingTypeName) {
      return { text: item.filingTypeName, cls: base.cls };
    }
    return base;
  }

  function wxStatusBadge(st) {
    var n = Number(st);
    if (n === 1) return '<span class="pd-status-pill pd-st-err">微信 停止访问</span>';
    if (n === 2) return '<span class="pd-status-pill pd-st-warn">微信 复制浏览器</span>';
    return '<span class="pd-status-pill pd-st-ok">微信 未拦截</span>';
  }

  function qqStatusBadge(st) {
    var n = Number(st);
    if (n === 1) return '<span class="pd-status-pill pd-st-err">QQ 拦截</span>';
    return '<span class="pd-status-pill pd-st-ok">QQ 未拦截</span>';
  }

  function defaultSortForGroup(group) {
    if (group === 'WEIGHT') return 'WEIGHT_ASC';
    if (group === 'BLOCKED') return 'WEIGHT_DESC';
    return 'SORT_DESC';
  }

  function detectDarkTheme(el) {
    try {
      var target = el.closest('section') || document.body;
      var bg = window.getComputedStyle(target).backgroundColor;
      var isTransparent = function (v) {
        return !v || v === 'transparent' || /^rgba\(\s*0\s*,\s*0\s*,\s*0\s*,\s*0(?:\.0+)?\s*\)$/.test(v);
      };
      if (isTransparent(bg)) {
        bg = window.getComputedStyle(document.body).backgroundColor;
      }
      if (isTransparent(bg)) {
        bg = window.getComputedStyle(document.documentElement).backgroundColor;
      }
      if (isTransparent(bg)) return false;
      var m = bg && bg.match(/rgba?\((\d+),\s*(\d+),\s*(\d+)/);
      if (!m) return false;
      var lum = 0.2126 * Number(m[1]) + 0.7152 * Number(m[2]) + 0.0722 * Number(m[3]);
      return lum < 120;
    } catch (e) {
      return false;
    }
  }

  function ensureModal() {
    var existing = document.getElementById('pd-weight-rules-modal');
    if (existing) return existing;
    var wrap = document.createElement('div');
    wrap.id = 'pd-weight-rules-modal';
    wrap.className = 'pd-modal-backdrop';
    wrap.setAttribute('role', 'dialog');
    wrap.setAttribute('aria-modal', 'true');
    wrap.setAttribute('aria-labelledby', 'pd-modal-title');
    wrap.innerHTML =
      '<div class="pd-modal">' +
        '<div class="pd-modal-hd">' +
          '<h3 id="pd-modal-title">微信权重说明</h3>' +
          '<button type="button" class="pd-modal-close" aria-label="关闭">&times;</button>' +
        '</div>' +
        '<p class="pd-modal-lead">微信权重用于衡量域名在微信生态内的访问抗风险参考等级：数值越高，历史上可承载的<strong>独立微信号（不同微信号）</strong>访问量级通常越大；负权或 -0 仅适合非微信直开场景（如浏览器打开、接口或备用业务）。</p>' +
        '<div class="pd-rule-group">' +
          '<div class="pd-rule-group-title">未拦截权重域名（权 0 ~ 权 6）</div>' +
          '<ul class="pd-rule-list">' +
            '<li><span class="pd-rule-tag pd-w-high">权 5 ~ 6</span><span>高权重老域名参考档，适合高并发微信分享与长期核心业务，历史上可承接万级以上不同微信号访问。</span></li>' +
            '<li><span class="pd-rule-tag pd-w-high">权 3 ~ 4</span><span>中高权重参考档，适合成熟推广与持续增长业务，历史上约千级至万级不同微信号访问参考。</span></li>' +
            '<li><span class="pd-rule-tag pd-w-mid">权 1 ~ 2</span><span>基础正权参考档，适合日常官网、活动页及中小型微信访问，历史上约百级至千级不同微信号访问参考。</span></li>' +
            '<li><span class="pd-rule-tag pd-w-zero">权 0</span><span>普通未拦截档，适合新项目测试、轻量分享或对微信高并发无强需求的业务。</span></li>' +
          '</ul>' +
        '</div>' +
        '<div class="pd-rule-group">' +
          '<div class="pd-rule-group-title">提示 / 拦截类域名（权 -0 ~ 权 -6）</div>' +
          '<ul class="pd-rule-list">' +
            '<li><span class="pd-rule-tag pd-w-warn">权 -0</span><span>微信提示「无法确认网页安全性」，需用户二次确认后打开，性价比高。</span></li>' +
            '<li><span class="pd-rule-tag pd-w-neg">权 -1 ~ -6</span><span>微信内提示「复制到浏览器打开」或「停止访问网页」，适合 APP、浏览器直连、下载站、API 或非微信流量场景。</span></li>' +
          '</ul>' +
        '</div>' +
        '<p class="pd-modal-note">说明：以上权重档位为结合历史微信检测表现整理的参考指标，不代表微信官方承诺；实际微信/QQ访问状态以页面实时检测标注为准。公开列表对主域名做两位星号脱敏，登录控制台后可查看完整域名并直接新增解析。</p>' +
      '</div>';
    document.body.appendChild(wrap);
    wrap.addEventListener('click', function (e) {
      if (e.target === wrap || e.target.closest('.pd-modal-close')) {
        wrap.classList.remove('is-open');
      }
    });
    document.addEventListener('keydown', function (e) {
      if (e.key === 'Escape') wrap.classList.remove('is-open');
    });
    return wrap;
  }

  function mount(root) {
    if (!root || root.dataset.pdMounted === '1') return;
    root.dataset.pdMounted = '1';

    var loginUrl = root.getAttribute('data-login-url') || '/account/records/domains?tab=domains';
    var titleText = root.getAttribute('data-title') || '实时可用域名列表';
    var subtitleText = root.getAttribute('data-subtitle') || '与控制台实时同步分组、备案、微信权重与月付积分；为防恶意扫描，公开列表对主域名统一隐藏两位。';

    var state = {
      groupType: 'DEFAULT',
      sortBy: 'SORT_DESC',
      keyword: '',
      viewMode: window.innerWidth < 768 ? 'card' : 'card',
      pageNum: 1,
      pageSize: window.innerWidth < 768 ? 6 : 9,
      loading: true,
      error: '',
      rows: [],
      groupCounts: { defaultCount: 0, blockedCount: 0, weightCount: 0 }
    };

    root.classList.add('pd-widget');
    if (detectDarkTheme(root)) {
      root.classList.add('pd-dark');
    }

    root.innerHTML =
      '<div class="pd-shell">' +
        '<div class="pd-top">' +
          '<div class="pd-top-copy">' +
            '<span class="pd-kicker">域名目录 · 实时同步</span>' +
            '<h2 class="pd-title">' + esc(titleText) + '</h2>' +
            '<p class="pd-subtitle">' + esc(subtitleText) + '</p>' +
          '</div>' +
          '<span class="pd-mask-badge"><span class="pd-mask-dot" aria-hidden="true"></span>域名与备案号均已打星号脱敏 · 登录后查看完整信息</span>' +
        '</div>' +
        '<div class="pd-toolbar">' +
          '<div class="pd-search-wrap">' +
            '<svg class="pd-search-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><circle cx="11" cy="11" r="7"/><path d="M21 21l-4.35-4.35"/></svg>' +
            '<input type="search" class="pd-search" placeholder="搜索脱敏域名 / 备案类型 / 权重，如 企业备案、未备案、权 4" aria-label="搜索公开域名列表">' +
            '<button type="button" class="pd-search-clear" aria-label="清空搜索">&times;</button>' +
          '</div>' +
          '<div class="pd-view-controls">' +
            '<div class="pd-view-switch" role="group" aria-label="视图切换">' +
              '<button type="button" class="pd-view-btn is-active" data-view="card">卡片</button>' +
              '<button type="button" class="pd-view-btn" data-view="list">列表</button>' +
            '</div>' +
            '<button type="button" class="pd-refresh-btn" data-action="refresh">刷新</button>' +
          '</div>' +
        '</div>' +
        '<div class="pd-groups" role="tablist" aria-label="域名分组">' +
          '<button type="button" role="tab" class="pd-group-tab is-active" data-group="DEFAULT">默认分组 <span class="pd-cnt" data-cnt="DEFAULT">-</span></button>' +
          '<button type="button" role="tab" class="pd-group-tab" data-group="BLOCKED">拦截分组 <span class="pd-cnt" data-cnt="BLOCKED">-</span></button>' +
          '<button type="button" role="tab" class="pd-group-tab" data-group="WEIGHT">权重分组 <span class="pd-cnt" data-cnt="WEIGHT">-</span></button>' +
        '</div>' +
        '<div class="pd-sort-row">' +
          '<button type="button" class="pd-sort-btn is-active" data-sort-kind="SORT">序号 高→低</button>' +
          '<button type="button" class="pd-sort-btn" data-sort-kind="PRICE">价格排序</button>' +
          '<button type="button" class="pd-sort-btn" data-sort-kind="WEIGHT">权重排序</button>' +
          '<button type="button" class="pd-help-btn" data-action="help">ⓘ 权重说明</button>' +
          '<span class="pd-summary-right" data-summary>加载中...</span>' +
        '</div>' +
        '<div class="pd-body"><div class="pd-state">正在同步最新域名与价格...</div></div>' +
        '<div class="pd-pager"></div>' +
      '</div>';

    var searchInput = root.querySelector('.pd-search');
    var clearBtn = root.querySelector('.pd-search-clear');
    var bodyEl = root.querySelector('.pd-body');
    var pagerEl = root.querySelector('.pd-pager');
    var summaryEl = root.querySelector('[data-summary]');

    function updateControlsUI() {
      root.querySelectorAll('.pd-group-tab').forEach(function (btn) {
        var active = btn.getAttribute('data-group') === state.groupType;
        btn.classList.toggle('is-active', active);
        btn.setAttribute('aria-selected', active ? 'true' : 'false');
      });
      var c = state.groupCounts || {};
      var map = { DEFAULT: c.defaultCount, BLOCKED: c.blockedCount, WEIGHT: c.weightCount };
      root.querySelectorAll('[data-cnt]').forEach(function (el) {
        var k = el.getAttribute('data-cnt');
        el.textContent = map[k] != null ? String(map[k]) : '-';
      });
      root.querySelectorAll('.pd-view-btn').forEach(function (btn) {
        btn.classList.toggle('is-active', btn.getAttribute('data-view') === state.viewMode);
      });
      root.querySelectorAll('.pd-sort-btn').forEach(function (btn) {
        var kind = btn.getAttribute('data-sort-kind');
        var active = state.sortBy.indexOf(kind + '_') === 0;
        btn.classList.toggle('is-active', active);
        if (kind === 'SORT') {
          btn.textContent = active ? (state.sortBy === 'SORT_ASC' ? '序号 低→高' : '序号 高→低') : '序号排序';
        } else if (kind === 'PRICE') {
          btn.textContent = active ? (state.sortBy === 'PRICE_DESC' ? '价格 高→低' : '价格 低→高') : '价格排序';
        } else if (kind === 'WEIGHT') {
          btn.textContent = active ? (state.sortBy === 'WEIGHT_DESC' ? '权重 高→低' : '权重 低→高') : '权重排序';
        }
      });
    }

    function renderRows() {
      updateControlsUI();
      if (state.loading) {
        bodyEl.innerHTML = '<div class="pd-state">正在同步最新域名与价格...</div>';
        pagerEl.innerHTML = '';
        summaryEl.textContent = '同步中...';
        return;
      }
      if (state.error) {
        bodyEl.innerHTML = '<div class="pd-state">' + esc(state.error) + '</div>';
        pagerEl.innerHTML = '';
        summaryEl.textContent = '';
        return;
      }
      var total = state.rows.length;
      var pageSize = window.innerWidth < 768 ? 6 : (state.viewMode === 'list' ? 12 : 9);
      state.pageSize = pageSize;
      var totalPages = Math.max(1, Math.ceil(total / pageSize));
      if (state.pageNum > totalPages) state.pageNum = totalPages;
      var start = (state.pageNum - 1) * pageSize;
      var slice = state.rows.slice(start, start + pageSize);

      summaryEl.textContent = '共 ' + total + ' 个域名 · 第 ' + state.pageNum + '/' + totalPages + ' 页';

      if (!slice.length) {
        bodyEl.innerHTML = '<div class="pd-state">当前条件下暂无匹配域名，请尝试切换分组或清空搜索词。</div>';
        pagerEl.innerHTML = '';
        return;
      }

      var useTable = state.viewMode === 'list' && window.innerWidth >= 768;
      var useMobileList = state.viewMode === 'list' && window.innerWidth < 768;
      if (useTable) {
        var trs = slice.map(function (item) {
          var fi = filingInfo(item);
          var filingNo = item.filingNumber ? esc(item.filingNumber) : '<span style="opacity:.55">—</span>';
          return (
            '<tr>' +
              '<td><div class="pd-domain-line"><span class="pd-domain-name">' + esc(item.domainName) + '</span>' + weightBadge(item.wxWeight) + '</div><div class="pd-group-label">' + esc(item.groupName || '全部会员组') + '</div></td>' +
              '<td><span class="pd-filing-pill ' + fi.cls + '">' + esc(fi.text) + '</span><div class="pd-filing-no" style="margin-top:4px">' + filingNo + '</div></td>' +
              '<td><span class="pd-price">' + esc(item.monthlyPoints != null ? item.monthlyPoints : '-') + '<small>积分/月</small></span></td>' +
              '<td><div class="pd-status-pills" style="justify-content:flex-start">' + wxStatusBadge(item.wxStatus) + qqStatusBadge(item.qqStatus) + '</div></td>' +
              '<td style="text-align:right"><a class="pd-cta" href="' + esc(loginUrl) + '">登录解析</a></td>' +
            '</tr>'
          );
        }).join('');
        bodyEl.innerHTML =
          '<div class="pd-table-wrap"><table class="pd-table">' +
            '<thead><tr><th>脱敏域名 / 权重</th><th>备案信息</th><th>月付价格</th><th>微信 / QQ 状态</th><th style="text-align:right">操作</th></tr></thead>' +
            '<tbody>' + trs + '</tbody>' +
          '</table></div>';
      } else if (useMobileList) {
        var rowsHtml = slice.map(function (item) {
          var fi = filingInfo(item);
          return (
            '<div class="pd-compact-item">' +
              '<div class="pd-compact-top">' +
                '<div class="pd-domain-line"><span class="pd-domain-name">' + esc(item.domainName) + '</span>' + weightBadge(item.wxWeight) + '</div>' +
                '<div class="pd-price">' + esc(item.monthlyPoints != null ? item.monthlyPoints : '-') + '<small>积分/月</small></div>' +
              '</div>' +
              '<div class="pd-compact-mid">' +
                '<span class="pd-filing-pill ' + fi.cls + '">' + esc(fi.text) + '</span>' +
                wxStatusBadge(item.wxStatus) + qqStatusBadge(item.qqStatus) +
              '</div>' +
              '<div class="pd-compact-bot">' +
                '<span class="pd-filing-no">' + esc(item.filingNumber || item.groupName || '全部会员组') + '</span>' +
                '<a class="pd-cta" href="' + esc(loginUrl) + '">登录解析</a>' +
              '</div>' +
            '</div>'
          );
        }).join('');
        bodyEl.innerHTML = '<div class="pd-compact-list">' + rowsHtml + '</div>';
      } else {
        var cards = slice.map(function (item) {
          var fi = filingInfo(item);
          var filingNo = item.filingNumber ? '<span class="pd-filing-no">' + esc(item.filingNumber) + '</span>' : '';
          return (
            '<article class="pd-card">' +
              '<div class="pd-card-head">' +
                '<div class="pd-domain-box">' +
                  '<div class="pd-domain-line"><span class="pd-domain-name">' + esc(item.domainName) + '</span>' + weightBadge(item.wxWeight) + '</div>' +
                  '<div class="pd-group-label">' + esc(item.groupName || '全部会员组') + '</div>' +
                '</div>' +
              '</div>' +
              '<div class="pd-filing-row">' +
                '<span class="pd-filing-pill ' + fi.cls + '">' + esc(fi.text) + '</span>' +
                filingNo +
              '</div>' +
              '<div class="pd-meta-split">' +
                '<div>' +
                  '<span class="pd-meta-label">月付价格</span>' +
                  '<div class="pd-price">' + esc(item.monthlyPoints != null ? item.monthlyPoints : '-') + '<small>积分/月</small></div>' +
                '</div>' +
                '<div class="pd-status-wrap">' +
                  '<span class="pd-meta-label">访问状态</span>' +
                  '<div class="pd-status-pills">' + wxStatusBadge(item.wxStatus) + qqStatusBadge(item.qqStatus) + '</div>' +
                '</div>' +
              '</div>' +
              '<a class="pd-cta" href="' + esc(loginUrl) + '">登录查看完整域名并解析</a>' +
            '</article>'
          );
        }).join('');
        bodyEl.innerHTML = '<div class="pd-grid">' + cards + '</div>';
      }

      renderPager(totalPages);
    }

    function renderPager(totalPages) {
      if (totalPages <= 1) {
        pagerEl.innerHTML = '';
        return;
      }
      var html = [];
      html.push('<button type="button" class="pd-page-btn" data-page="' + (state.pageNum - 1) + '"' + (state.pageNum <= 1 ? ' disabled' : '') + '>上一页</button>');
      var start = Math.max(1, state.pageNum - 2);
      var end = Math.min(totalPages, start + 4);
      start = Math.max(1, end - 4);
      for (var p = start; p <= end; p++) {
        html.push('<button type="button" class="pd-page-btn' + (p === state.pageNum ? ' is-active' : '') + '" data-page="' + p + '">' + p + '</button>');
      }
      html.push('<button type="button" class="pd-page-btn" data-page="' + (state.pageNum + 1) + '"' + (state.pageNum >= totalPages ? ' disabled' : '') + '>下一页</button>');
      pagerEl.innerHTML = html.join('');
    }

    var reqSeq = 0;
    function fetchDomains() {
      reqSeq++;
      var cur = reqSeq;
      state.loading = true;
      state.error = '';
      renderRows();

      var params = new URLSearchParams();
      params.set('groupType', state.groupType);
      params.set('sortBy', state.sortBy);
      if (state.keyword) params.set('keyword', state.keyword);

      fetch(API_URL + '?' + params.toString(), { credentials: 'omit' })
        .then(function (r) {
          if (!r.ok) throw new Error('HTTP ' + r.status);
          return r.json();
        })
        .then(function (json) {
          if (cur !== reqSeq) return;
          if (!json || json.code !== 200 || !json.data) {
            throw new Error((json && json.msg) || '域名列表加载失败');
          }
          state.rows = Array.isArray(json.data.rows) ? json.data.rows : [];
          state.groupCounts = json.data.groupCounts || state.groupCounts;
          state.loading = false;
          renderRows();
        })
        .catch(function () {
          if (cur !== reqSeq) return;
          state.loading = false;
          state.error = '暂时无法获取域名目录，请点击右上角刷新重试或直接登录控制台查看。';
          renderRows();
        });
    }

    var searchTimer = null;
    searchInput.addEventListener('input', function () {
      var val = searchInput.value.trim();
      clearBtn.classList.toggle('show', val.length > 0);
      clearTimeout(searchTimer);
      searchTimer = setTimeout(function () {
        state.keyword = val;
        state.pageNum = 1;
        fetchDomains();
      }, 220);
    });

    clearBtn.addEventListener('click', function () {
      searchInput.value = '';
      clearBtn.classList.remove('show');
      state.keyword = '';
      state.pageNum = 1;
      fetchDomains();
    });

    root.addEventListener('click', function (e) {
      var groupBtn = e.target.closest('.pd-group-tab');
      if (groupBtn) {
        var nextGroup = groupBtn.getAttribute('data-group');
        if (nextGroup && nextGroup !== state.groupType) {
          state.groupType = nextGroup;
          state.sortBy = defaultSortForGroup(nextGroup);
          state.pageNum = 1;
          fetchDomains();
        }
        return;
      }
      var sortBtn = e.target.closest('.pd-sort-btn');
      if (sortBtn) {
        var kind = sortBtn.getAttribute('data-sort-kind');
        if (kind === 'SORT') {
          state.sortBy = state.sortBy === 'SORT_DESC' ? 'SORT_ASC' : 'SORT_DESC';
        } else if (kind === 'PRICE') {
          state.sortBy = state.sortBy === 'PRICE_ASC' ? 'PRICE_DESC' : 'PRICE_ASC';
        } else if (kind === 'WEIGHT') {
          if (state.sortBy === 'WEIGHT_ASC') state.sortBy = 'WEIGHT_DESC';
          else if (state.sortBy === 'WEIGHT_DESC') state.sortBy = 'WEIGHT_ASC';
          else state.sortBy = state.groupType === 'BLOCKED' ? 'WEIGHT_DESC' : 'WEIGHT_ASC';
        }
        state.pageNum = 1;
        fetchDomains();
        return;
      }
      var viewBtn = e.target.closest('.pd-view-btn');
      if (viewBtn) {
        state.viewMode = viewBtn.getAttribute('data-view') || 'card';
        state.pageNum = 1;
        renderRows();
        return;
      }
      if (e.target.closest('[data-action="refresh"]')) {
        fetchDomains();
        return;
      }
      if (e.target.closest('[data-action="help"]')) {
        ensureModal().classList.add('is-open');
        return;
      }
      var pageBtn = e.target.closest('.pd-page-btn');
      if (pageBtn && !pageBtn.disabled) {
        var nextPage = Number(pageBtn.getAttribute('data-page'));
        if (nextPage >= 1) {
          state.pageNum = nextPage;
          renderRows();
          var rect = root.getBoundingClientRect();
          if (rect.top < 0) {
            root.scrollIntoView({ behavior: 'smooth', block: 'start' });
          }
        }
      }
    });

    var resizeTimer = null;
    window.addEventListener('resize', function () {
      clearTimeout(resizeTimer);
      resizeTimer = setTimeout(function () {
        if (!state.loading && !state.error) renderRows();
      }, 200);
    });

    fetchDomains();
  }

  function initAll() {
    document.querySelectorAll('[data-public-domains]').forEach(mount);
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', initAll);
  } else {
    initAll();
  }
})();
