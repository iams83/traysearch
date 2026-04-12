package traysearch;

import java.awt.AWTException;
import java.awt.BorderLayout;
import java.awt.Color;
import java.awt.Component;
import java.awt.Cursor;
import java.awt.Dimension;
import java.awt.Font;
import java.awt.KeyboardFocusManager;
import java.awt.MouseInfo;
import java.awt.Point;
import java.awt.Robot;
import java.awt.Toolkit;
import java.awt.event.FocusEvent;
import java.awt.event.FocusListener;
import java.awt.event.InputEvent;
import java.awt.event.KeyAdapter;
import java.awt.event.KeyEvent;
import java.awt.event.MouseAdapter;
import java.awt.event.MouseEvent;
import java.awt.event.MouseListener;
import java.awt.event.WindowAdapter;
import java.awt.event.WindowEvent;
import java.awt.event.ActionEvent;
import java.awt.event.ActionListener;
import java.io.IOException;
import java.util.Collections;

import javax.swing.DefaultListCellRenderer;
import javax.swing.JFrame;
import javax.swing.JLabel;
import javax.swing.JList;
import javax.swing.JMenuItem;
import javax.swing.JOptionPane;
import javax.swing.JPanel;
import javax.swing.JPopupMenu;
import javax.swing.JScrollPane;
import javax.swing.JTextField;
import javax.swing.KeyStroke;
import javax.swing.ListModel;
import javax.swing.SwingUtilities;
import javax.swing.Timer;
import javax.swing.border.EmptyBorder;
import javax.swing.event.DocumentEvent;
import javax.swing.event.DocumentListener;
import traysearch.Suggestion.Modifier;
import traysearch.rsrc.Resources;

public class SearchDialog extends JFrame implements SuggestionObserver
{
    static final public int DIALOG_WIDTH = 800;
    public static final int DIALOG_HEIGHT_COLLAPSED = 30;
    public static final int DIALOG_HEIGHT_EXPANDED = 200;

    public static final Color TURQUESA_COLOR = new Color(0x00ccca);

    static final public Font FONT = new Font("Verdana", Font.PLAIN, 14);
    static final public Font ITALIC_FONT = new Font("Verdana", Font.ITALIC, 10);

    static public boolean isAutofocusEnabled = true;

    final private JLabel     searchIcon = new JLabel(Resources.AppIconMini);
    final private JTextField searchTextField = new JTextField();
          private JPanel     upperCenterPanel = null, hintLabelPanel = null;
    final private JLabel     searchTextFieldPopupIcon = new JLabel(Resources.ShortcutIcon);

    MouseAdapter searchTextFieldMouseListener = new MouseAdapter()
    {
        @Override
        public void mouseClicked(MouseEvent e)
        {
            if (e.getButton() == MouseEvent.BUTTON3)
            {
                JPopupMenu popup = createSuggestionPopup(SearchDialog.this.selectedSuggestion);
                
                if (popup != null)
                    popup.show((Component) e.getSource(), e.getX(), e.getY());
            }
        }
    };
    
    final private JList<Suggestion> suggestionsArea = new JList<Suggestion>();
    
    final private History history;

    private Suggestion selectedSuggestion;
    
    @SuppressWarnings("unchecked")
    public SearchDialog(TraySearch traySearch, History history) throws IOException
    {
        this.history = history;
        
        this.setSize(DIALOG_WIDTH, DIALOG_HEIGHT_COLLAPSED);
        this.setUndecorated(true);
        this.setAlwaysOnTop(true);

        this.suggestionsArea.setCellRenderer(new DefaultListCellRenderer()
        {
            @Override
            public Component getListCellRendererComponent(@SuppressWarnings("rawtypes") JList list, 
                Object value, int index, boolean isSelected, boolean cellHasFocus)
            {
                SearchDialog.this.setSize(DIALOG_WIDTH, DIALOG_HEIGHT_EXPANDED);

                final JLabel label = (JLabel) 
                        super.getListCellRendererComponent(list, value, index, isSelected, cellHasFocus);

                Suggestion suggestion = (Suggestion) value;
                
                label.setText(suggestion.displayString);
                label.setIcon(suggestion.icon);

                if (suggestion.color != null)
                    label.setForeground(suggestion.color);

                JPanel panel = new JPanel(new BorderLayout(5, 0));

                if (isSelected)
                    panel.setBorder(label.getBorder());
                else
                    panel.setBorder(new EmptyBorder(1, 1, 1, 1));
                
                if (isSelected)
                    panel.setBackground(label.getBackground());
                else if (suggestion.background != null)
                    panel.setBackground(suggestion.background);
                else
                    panel.setBackground(Color.white);
                
                label.setBorder(null);
                label.setBackground(new Color(0, 0, 0, 0));

                panel.setPreferredSize(new Dimension(DIALOG_WIDTH - 100, 20)); 
                panel.add(label, BorderLayout.WEST);
                
                String hintText = suggestion.getHintText();
                
                if (hintText != null)
                    panel.add(addHintLabelToPanel(isSelected, hintText, null));
                
                return panel;
            }
        });
        
        this.suggestionsArea.setFont(FONT);
        this.searchTextField.setFont(FONT);
        this.searchIcon     .setBorder(new EmptyBorder(2, 2, 2, 2));
        this.searchTextField.setBorder(new EmptyBorder(1, 2, 1, 1));
        this.suggestionsArea.setBorder(new EmptyBorder(1, 1, 1, 1));
        
        this.searchTextFieldPopupIcon.setBorder(new EmptyBorder(2, 5, 2, 5));
        this.searchTextFieldPopupIcon.addMouseListener(new MouseListener()
        {
            @Override
            public void mouseClicked(MouseEvent e)
            {
                if (SearchDialog.this.selectedSuggestion != null)
                {
                    JPopupMenu popupMenu = createSuggestionPopup(SearchDialog.this.selectedSuggestion);
                    
                    if (popupMenu != null)
                        popupMenu.show(SearchDialog.this.searchTextFieldPopupIcon, 
                                SearchDialog.this.searchTextFieldPopupIcon.getWidth() - popupMenu.getPreferredSize().width, 
                                SearchDialog.this.searchTextFieldPopupIcon.getHeight());
                }
                else if (SearchDialog.this.searchTextField.getText().isEmpty())
                {
                    SearchDialog.this.setSearchTextFieldText("*");
                    
                    SearchDialog.this.autocomplete();
                    
                    SearchDialog.this.updateHintLabel();
                }
            }

            @Override
            public void mouseEntered(MouseEvent arg0)
            {
                if (SearchDialog.this.searchTextField.getText().isEmpty())
                    SearchDialog.this.searchTextFieldPopupIcon.setIcon(Resources.ShortcutIconPressed);
                else
                    SearchDialog.this.searchTextFieldPopupIcon.setIcon(Resources.ConfigurationIconPressed);
            }

            @Override
            public void mouseExited(MouseEvent arg0)
            {
                if (SearchDialog.this.searchTextField.getText().isEmpty())
                    SearchDialog.this.searchTextFieldPopupIcon.setIcon(Resources.ShortcutIcon);
                else
                    SearchDialog.this.searchTextFieldPopupIcon.setIcon(Resources.ConfigurationIcon);
            }

            @Override
            public void mousePressed(MouseEvent e)
            {
                if (SearchDialog.this.searchTextField.getText().isEmpty())
                    SearchDialog.this.searchTextFieldPopupIcon.setIcon(Resources.ShortcutIcon);
                else
                    SearchDialog.this.searchTextFieldPopupIcon.setIcon(Resources.ConfigurationIcon);
            }

            @Override
            public void mouseReleased(MouseEvent e)
            {
                if (SearchDialog.this.searchTextField.getText().isEmpty())
                    SearchDialog.this.searchTextFieldPopupIcon.setIcon(Resources.ShortcutIconPressed);
                else
                    SearchDialog.this.searchTextFieldPopupIcon.setIcon(Resources.ConfigurationIconPressed);
            }
        });
                
        JScrollPane scrollableSuggestionsArea = new JScrollPane(this.suggestionsArea);
        scrollableSuggestionsArea.setBorder(new EmptyBorder(0, 0, 0, 0));
        
        JPanel searchTextFieldPanel = new JPanel(new BorderLayout());
        searchTextFieldPanel.setBorder(new EmptyBorder(0, 0, 0, 0));
        searchTextFieldPanel.add(this.searchTextField, BorderLayout.WEST);
        
        this.upperCenterPanel = new JPanel(new BorderLayout(5, 0));
        this.upperCenterPanel.setBackground(Color.white);
        this.upperCenterPanel.add(this.searchTextField, BorderLayout.WEST);

        JPanel upperPanel = new JPanel(new BorderLayout());
        upperPanel.setBackground(Color.white);
        upperPanel.add(this.searchIcon, BorderLayout.WEST);
        upperPanel.add(this.upperCenterPanel);
        upperPanel.add(this.searchTextFieldPopupIcon, BorderLayout.EAST);
        
        JPanel panel = new JPanel(new BorderLayout(2, 2));
        panel.setBackground(TURQUESA_COLOR);
        panel.add(upperPanel, BorderLayout.NORTH);
        panel.add(scrollableSuggestionsArea);
        
        JPanel containingPanel = new JPanel(new BorderLayout());
        containingPanel.setBorder(new EmptyBorder(5, 5, 5, 5));
        containingPanel.setBackground(TURQUESA_COLOR);
        containingPanel.add(panel);
        
        this.setLayout(new BorderLayout());
        this.add(containingPanel);

        this.searchTextField.setFocusTraversalKeys(
                KeyboardFocusManager.FORWARD_TRAVERSAL_KEYS, Collections.EMPTY_SET);
        
        this.searchTextField.addKeyListener(new KeyAdapter() 
        {
            final private Timer tabTimer = new Timer(500, new ActionListener()
            {
                @Override
                public void actionPerformed(ActionEvent e)
                {
                    // Do nothing
                }
            });
            
            {
                this.tabTimer.setRepeats(false);
            }
            
            public void keyPressed(KeyEvent e)
            {
                if (e.getKeyCode() == KeyEvent.VK_TAB)
                {
                    if (this.tabTimer.isRunning())
                    {
                        if (SearchDialog.this.selectedSuggestion != null)
                        {
                            Suggestion selectedItem = SearchDialog.this.selectedSuggestion.expand(SearchDialog.this.searchTextField.getText());
                            
                            if (selectedItem != null && 
                                !SearchDialog.this.searchTextField.getText().equals(selectedItem.displayString))
                            {
                                SearchDialog.this.selectedSuggestion = selectedItem; 
                                
                                SearchDialog.this.setSearchTextFieldText(selectedItem.displayString);
                                SearchDialog.this.searchTextField.requestFocus();
                                SearchDialog.this.searchTextField.setCaretPosition(selectedItem.displayString.length());

                                SearchDialog.this.autocomplete();
                            }
                        }
                    }
                    else if (SearchDialog.this.suggestionsArea.getModel().getSize() == 1)
                    {
                        Suggestion selectedItem = SearchDialog.this.suggestionsArea.getModel().getElementAt(0);
                        
                        if (!SearchDialog.this.searchTextField.getText().equals(selectedItem.displayString))
                        {
                            SearchDialog.this.selectedSuggestion = selectedItem; 
                            
                            SearchDialog.this.setSearchTextFieldText(selectedItem.displayString);
                            SearchDialog.this.searchTextField.requestFocus();
                            SearchDialog.this.searchTextField.setCaretPosition(selectedItem.displayString.length());
                            
                            SearchDialog.this.autocomplete();
                        }
                    }
                    else if (SearchDialog.this.suggestionsArea.getModel().getSize() > 1)
                    {
                        String newDisplayString = null;
                        
                        ListModel<Suggestion> model = SearchDialog.this.suggestionsArea.getModel();

                        String currentDisplayString = SearchDialog.this.searchTextField.getText();
                        
                        for (int i = 0; i < model.getSize(); i ++)
                        {
                            Suggestion item = model.getElementAt(i);
                            
                            if (item.canBeUsedForTabs())
                            {
                                if (item.displayString.toLowerCase().startsWith(currentDisplayString.toLowerCase()))
                                {
                                    if (newDisplayString == null)
                                        newDisplayString = item.displayString;
                                    
                                    else
                                    {
                                        for (int c = currentDisplayString.length(); c < newDisplayString.length() 
                                                && c < item.displayString.length(); c ++)
                                        {
                                            if (Character.toLowerCase(newDisplayString.charAt(c)) != 
                                                    Character.toLowerCase(item.displayString.charAt(c)))
                                            {
                                                newDisplayString = newDisplayString.substring(0, c);
                                                break;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        
                        if (newDisplayString != null && !currentDisplayString.equals(newDisplayString))
                        {
                            SearchDialog.this.setSearchTextFieldText(newDisplayString);
                            SearchDialog.this.searchTextField.requestFocus();
                            SearchDialog.this.searchTextField.setCaretPosition(newDisplayString.length());
    
                            SearchDialog.this.autocomplete();
                        }
                        else
                        {
                            this.tabTimer.start();
                        }
                    }
                    else
                    {
                        this.tabTimer.start();
                    }
                }
                else
                {
                    this.tabTimer.stop();
                    
                    if (e.getKeyCode() == KeyEvent.VK_ENTER)
                    {
                        if (SearchDialog.this.selectedSuggestion != null)
                        {
                            SearchDialog.this.setVisible(false);
                            
                            run(Modifier.valueOf(e), SearchDialog.this.selectedSuggestion);
                        }
                    }
                    else if (e.getKeyCode() == KeyEvent.VK_ESCAPE)
                    {
                        SearchDialog.this.setVisible(false);
                    }
                    else if (e.getKeyCode() == KeyEvent.VK_DOWN)
                    {
                        if (SearchDialog.this.suggestionsArea.getModel().getSize() > 0)
                        {
                            SearchDialog.this.suggestionsArea.requestFocus();
                            SearchDialog.this.suggestionsArea.setSelectedIndex(0);
                        }
                    }
                    else if ((e.getKeyCode() == KeyEvent.VK_C || e.getKeyCode() == KeyEvent.VK_X) && 
                    		e.isControlDown())
                    {
                        if (SearchDialog.this.selectedSuggestion != null)
                        {
                            SearchDialog.this.history.addFirst(SearchDialog.this.selectedSuggestion);
                        
                            SearchDialog.this.autocomplete();
                        }
                    }
                    else if (e.getKeyCode() == KeyEvent.VK_CONTEXT_MENU)
                    {
                        if (SearchDialog.this.selectedSuggestion != null)
                        {
                            JPopupMenu popupMenu = createSuggestionPopup(SearchDialog.this.selectedSuggestion);
                            
                            if (popupMenu != null)
                                popupMenu.show(SearchDialog.this.searchTextField, 
                                        0, SearchDialog.this.searchTextField.getHeight());
                        }
                    }
                }
                
                SearchDialog.this.updateHintLabel();
            }
        });

        this.upperCenterPanel.addMouseListener(new MouseAdapter()
        {
            @Override
            public void mouseReleased(MouseEvent e)
            {
                SearchDialog.this.searchTextField.requestFocus();
                
                SearchDialog.this.searchTextField.setCaretPosition(SearchDialog.this.searchTextField.getText().length());
            }
        });

        this.searchTextField.addMouseListener(searchTextFieldMouseListener);
        this.upperCenterPanel.addMouseListener(searchTextFieldMouseListener);
        
        this.suggestionsArea.addFocusListener(new FocusListener()
        {
            public void focusLost(FocusEvent e)
            {
                SearchDialog.this.suggestionsArea.clearSelection();
                
                SearchDialog.this.updateHintLabel();
            }
            
            public void focusGained(FocusEvent arg0)
            {
            }
        });
        
        this.suggestionsArea.addMouseListener(new MouseAdapter()
        {
            private int currentIndex = 0;
            
            @Override
            public void mouseClicked(MouseEvent e)
            {
                Component source = (Component) e.getSource();
                source.getParent().dispatchEvent(e); // 2x getParent() because JTextArea->JPanel->JRadio

                if (e.getButton() == MouseEvent.BUTTON1)
                {
                    if (SearchDialog.this.suggestionsArea.getSelectedValue() == null)
                    {
                        SearchDialog.this.searchTextField.requestFocus();
                    }
                    else if (e.getClickCount() == 1)
                    {
                        final int index = ++ this.currentIndex;
                        
                        Timer t = new Timer(500, new ActionListener()
                        {
                            @Override
                            public void actionPerformed(ActionEvent e)
                            {
                                Suggestion selectedItem = SearchDialog.this.suggestionsArea.getSelectedValue(); 
                                
                                if (index == currentIndex && selectedItem != null &&
                                    !SearchDialog.this.searchTextField.getText().equals(selectedItem.displayString))
                                {
                                    SearchDialog.this.selectedSuggestion = selectedItem; 
                                    SearchDialog.this.setSearchTextFieldText(selectedItem.displayString);
                                    SearchDialog.this.searchTextField.requestFocus();
                                    SearchDialog.this.searchTextField.setCaretPosition(selectedItem.displayString.length());
                                    
                                    SearchDialog.this.autocomplete();
                                }
                            }
                        });
                        
                        t.setRepeats(false);
                        
                        t.start();
                    }
                    else if (e.getClickCount() == 2)
                    {
                        this.currentIndex ++;
                        
                        Suggestion selectedItem = SearchDialog.this.suggestionsArea.getSelectedValue(); 
                        
                        if (selectedItem != null)
                        {
                            SearchDialog.this.setVisible(false);
    
                            run(Modifier.valueOf(e), selectedItem);
                        }
                    }
                }
                else if (e.getButton() == MouseEvent.BUTTON3)
                {
                    int index = SearchDialog.this.suggestionsArea.locationToIndex(e.getPoint());
                    
                    if (index != -1)
                    {
                        SearchDialog.this.suggestionsArea.setSelectedIndex(index);
                        
                        Suggestion suggestion = SearchDialog.this.suggestionsArea.getModel().getElementAt(index);
                        
                        JPopupMenu popup = createSuggestionPopup(suggestion);
                        
                        popup.show(SearchDialog.this.suggestionsArea, e.getX(), e.getY());

                        SearchDialog.this.suggestionsArea.requestFocus();
                    }
                }
                
                SearchDialog.this.updateHintLabel();
            }
        });

        this.suggestionsArea.setFocusTraversalKeys(
                KeyboardFocusManager.FORWARD_TRAVERSAL_KEYS, Collections.EMPTY_SET);
        
        this.suggestionsArea.addKeyListener(new KeyAdapter()
        {
            @Override
            public void keyPressed(KeyEvent e)
            {
                if (e.getKeyCode() == KeyEvent.VK_UP && suggestionsArea.getSelectedIndex() == 0)
                {
                    SearchDialog.this.searchTextField.requestFocus();
                }
                else if (e.getKeyCode() == KeyEvent.VK_UP || e.getKeyCode() == KeyEvent.VK_DOWN)
                {
                    // Navigating with arrow keys, perfect: consume event!
                }
                else if (e.getKeyCode() == KeyEvent.VK_ESCAPE)
                {
                    SearchDialog.this.searchTextField.requestFocus();
                }
                else if (e.getKeyCode() == KeyEvent.VK_ENTER)
                {
                    Suggestion selectedItem = SearchDialog.this.suggestionsArea.getSelectedValue(); 
                    
                    if (selectedItem != null)
                    {
                        SearchDialog.this.setVisible(false);
    
                        run(Modifier.valueOf(e), selectedItem);
                    }
                }
                else if (e.getKeyCode() == KeyEvent.VK_BACK_SPACE || e.getKeyCode() == KeyEvent.VK_DELETE)
                {
                    Suggestion selectedItem = SearchDialog.this.suggestionsArea.getSelectedValue(); 
                    
                    if (selectedItem != null)
                    {
                        SearchDialog.this.history.remove(selectedItem);
                        
                        SearchDialog.this.autocomplete();
                        
                        SearchDialog.this.searchTextField.requestFocus();
                    }
                }
                else if (e.getKeyCode() != KeyEvent.VK_CONTROL)
                {
                    Suggestion selectedItem = SearchDialog.this.suggestionsArea.getSelectedValue(); 
                    
                    if (selectedItem == null)
                    {
                        SearchDialog.this.setSearchTextFieldText("");
                        
                        SearchDialog.this.autocomplete();
                    }
                    else if (!SearchDialog.this.searchTextField.getText().equals(selectedItem.displayString))
                    {
                        if ((e.getKeyCode() == KeyEvent.VK_C || e.getKeyCode() == KeyEvent.VK_X) && 
                                e.isControlDown())
                        {
                            SearchDialog.this.history.addFirst(selectedItem);
                        }
                        
                        SearchDialog.this.selectedSuggestion = selectedItem; 
                        
                        SearchDialog.this.setSearchTextFieldText(selectedItem.displayString);
                        SearchDialog.this.searchTextField.requestFocus();
                        SearchDialog.this.searchTextField.setCaretPosition(selectedItem.displayString.length());
                        
                        SearchDialog.this.autocomplete();
                    }
                }
                
                SearchDialog.this.updateHintLabel();
            }
        });
        
        this.searchTextField.getDocument().addDocumentListener(new DocumentListener()
        {
            @Override
            public void removeUpdate(DocumentEvent e)
            {
                SearchDialog.this.selectedSuggestion = null; 
                
                SearchDialog.this.autocomplete();
                
                SearchDialog.this.updateHintLabel();
            }
            
            @Override
            public void insertUpdate(DocumentEvent e)
            {
                SearchDialog.this.selectedSuggestion = null; 
                
                SearchDialog.this.autocomplete();
                
                SearchDialog.this.updateHintLabel();
            }
            
            @Override
            public void changedUpdate(DocumentEvent e)
            {
                SearchDialog.this.selectedSuggestion = null; 
                
                SearchDialog.this.autocomplete();
                
                SearchDialog.this.updateHintLabel();
            }
        });
        
        this.addWindowListener(new WindowAdapter()
        {
            @Override
            public void windowDeactivated(WindowEvent e)
            {
                if(e.getOppositeWindow() == null)
                {
                    SearchDialog.this.setVisible(false);
                }
            }
        });
        
        containingPanel.setCursor(Cursor.getPredefinedCursor(Cursor.MOVE_CURSOR));
        panel.setCursor(Cursor.getPredefinedCursor(Cursor.DEFAULT_CURSOR));
        
        new ComponentMover(this, containingPanel);
    }

    public void exec()
    {
        Dimension screenSize = Toolkit.getDefaultToolkit().getScreenSize();
        
        this.setLocation(
                (int) (screenSize.getWidth() - DIALOG_WIDTH) / 2,
                (int) (screenSize.getHeight() - DIALOG_HEIGHT_EXPANDED) / 2);
        
        SwingUtilities.invokeLater(new Runnable()
        {
            @Override
            public void run()
            {
                SearchDialog.this.setSearchTextFieldText("");
                
                SearchDialog.this.suggestionsArea.ensureIndexIsVisible(0);
                
                SearchDialog.this.searchTextFieldPopupIcon.setIcon(Resources.ShortcutIcon);
                SearchDialog.this.searchTextFieldPopupIcon.setVisible(true);
                
                SearchDialog.this.autocomplete();

                SearchDialog.this.updateHintLabel();
                
                SearchDialog.this.setVisible(true);

                if (isAutofocusEnabled)
                {
	                try
	                {
	                    Robot robot = new Robot();
	                    
	                    Point p0 = MouseInfo.getPointerInfo().getLocation();
	                    Point p1 = SearchDialog.this.searchTextField.getLocationOnScreen();
	                    
	                    robot.mouseMove(
	                            p1.x + SearchDialog.this.searchTextField.getWidth() / 2, 
	                            p1.y + SearchDialog.this.searchTextField.getHeight() / 2);
	                    
	                    robot.mousePress(InputEvent.BUTTON1_DOWN_MASK);
	                    robot.mouseRelease(InputEvent.BUTTON1_DOWN_MASK);
	
	                    robot.mouseMove(p0.x, p0.y);
	                }
	                catch (AWTException e)
	                {
	                    SearchDialog.showMessageDialog(SearchDialog.this, e);
	                }
                }
            }
        });
    }
    
    private void setSearchTextFieldText(String text)
    {
        if (text.startsWith(this.searchTextField.getText()))
        {
            // Avoiding removeUpdate in documentListener as possible
            
            int existingTextLength = this.searchTextField.getDocument().getLength();
            
            this.searchTextField.setCaretPosition(existingTextLength);
            this.searchTextField.replaceSelection(text.substring(existingTextLength));
        }
        else
        {
            this.searchTextField.setText(text);
        }
    }

    public void autocomplete()
    {
        final AutocompleterWorker autocompleter = new AutocompleterWorker(this.searchTextField.getText(), this.history, this)
        {
            @Override
            public void done()
            {
                if (!this.wasDeprecated())
                {
                    if (this.listModel.isEmpty())
                    {
                        SearchDialog.this.setSize(DIALOG_WIDTH, DIALOG_HEIGHT_COLLAPSED);
                        SearchDialog.this.searchTextField.requestFocus();
                    }
    
                    SearchDialog.this.suggestionsArea.setModel(this.listModel.getListModel());
                }         
            }
        };
     
        if (this.selectedSuggestion == null)
            this.selectedSuggestion = autocompleter.validate(this.searchTextField.getText(), this);
        
        if (this.searchTextField.getText().isEmpty())
        {
            this.searchIcon.setIcon(Resources.AppIconMini);

            this.searchTextFieldPopupIcon.setIcon(Resources.ShortcutIcon);
            this.searchTextFieldPopupIcon.setVisible(true);
        }
        else if (this.selectedSuggestion == null)
        {
            this.searchIcon.setIcon(Resources.AppIconMini);
            
            this.searchTextField.setForeground(Color.red.darker());
            
            this.searchTextFieldPopupIcon.setVisible(false);
        }
        else
        {
            this.searchIcon.setIcon(
                    this.selectedSuggestion.icon == null ? Resources.AppIconMini : this.selectedSuggestion.icon);

            this.searchTextField.setForeground(
                    this.selectedSuggestion.color == null ? Color.black : this.selectedSuggestion.color);

            this.searchTextFieldPopupIcon.setIcon(Resources.ConfigurationIcon);
            this.searchTextFieldPopupIcon.setVisible(true);
        }

        autocompleter.execute();
        
        Timer timer = new Timer(100, new ActionListener()
        {
            @Override
            public void actionPerformed(ActionEvent e)
            {
                if (!autocompleter.wasDeprecated())
                {
                    if (autocompleter.listModel.isEmpty())
                    {
                        SearchDialog.this.setSize(DIALOG_WIDTH, DIALOG_HEIGHT_COLLAPSED);
                        SearchDialog.this.searchTextField.requestFocus();
                    }

                    SearchDialog.this.suggestionsArea.setModel(autocompleter.listModel.getListModel());
                }
            }
        });
        
        timer.setRepeats(false);
        timer.start();
        
        Throwable throwable = autocompleter.getThrowable();

        if (throwable != null)
            showMessageDialog(SearchDialog.this, throwable);
    }

    public JPopupMenu createSuggestionPopup(Suggestion suggestion)
    {
        if (suggestion == null)
        {
            return null;
        }
        else
        {
            JPopupMenu popup = new JPopupMenu();
            
            suggestion.fillSuggestionPopup(popup, this);
            
            if (suggestion.canBeSavedInHistory())
            {
                if (this.history.contains(suggestion))
                {
                    JMenuItem removeFromHistory = new JMenuItem(
                            Messages.getString("Autocompleter.RemoveFromHistory"));
                    
                    removeFromHistory.setAccelerator(KeyStroke.getKeyStroke(KeyEvent.VK_DELETE, 0));
                    
                    removeFromHistory.addActionListener(new ActionListener()
                    {
                        @Override
                        public void actionPerformed(ActionEvent e)
                        {
                            SearchDialog.this.history.remove(suggestion);
                            
                            SearchDialog.this.autocomplete();
    
                            SearchDialog.this.updateHintLabel();
                            
                            SearchDialog.this.searchTextField.requestFocus();
                        }
                    });
                    
                    popup.addSeparator();
                    popup.add(removeFromHistory);
                }
                else
                {
                    JMenuItem addToHistory = new JMenuItem(
                            Messages.getString("Autocompleter.AddToHistory"));
                    
                    addToHistory.setAccelerator(KeyStroke.getKeyStroke(KeyEvent.VK_C, InputEvent.CTRL_DOWN_MASK));
                    
                    addToHistory.addActionListener(new ActionListener()
                    {
                        @Override
                        public void actionPerformed(ActionEvent e)
                        {
                            SearchDialog.this.history.addFirst(suggestion);
                        }
                    });
                    
                    popup.addSeparator();
                    popup.add(addToHistory);
                }
            }
            
            return popup;
        }
    }

    private void run(Modifier modifier, Suggestion selectedSuggestion)
    {
        Suggestion cleanSuggestion = selectedSuggestion.completeSuggestion();
        
            SearchDialog.this.history.addFirst(cleanSuggestion);
      
        SwingUtilities.invokeLater(new Runnable()
        {
            @Override
            public void run()
            {
                cleanSuggestion.run(modifier, SearchDialog.this);
            }
        });
    }

    public static void showMessageDialog(JFrame parent, Throwable e)
    {
        e.printStackTrace(System.err);
        
        if (e.getMessage() == null)
        {
            JOptionPane.showMessageDialog(parent, e.getClass().getSimpleName());
        }
        else
        {
            JOptionPane.showMessageDialog(parent, e.getClass().getSimpleName() + ": " + e.getMessage());
        }
    }

    @Override
    public JFrame getFrame()
    {
        return this;
    }

    @Override
    public void acceptCommand(Suggestion suggestion)
    {
            this.history.addFirst(suggestion);
        
        this.setVisible(false);
    }

    private JPanel addHintLabelToPanel(boolean isSelected, String hintText, MouseAdapter textFieldMouseListener)
    {
        MouseAdapter transparentEffectMouseListener = new MouseAdapter()
        {
            @Override
            public void mouseReleased(MouseEvent e)
            {
                SearchDialog.this.searchTextField.requestFocus();
                
                SearchDialog.this.searchTextField.setCaretPosition(SearchDialog.this.searchTextField.getText().length());
            }
        };

        JLabel rightLabel = new JLabel(hintText);
        rightLabel.setBackground(new Color(0, 0, 0, 0));
        rightLabel.setForeground(new Color(isSelected ? 0x808080 : 0xc0c0c0));
        rightLabel.setFont(ITALIC_FONT);
        rightLabel.addMouseListener(transparentEffectMouseListener);
        
        if (textFieldMouseListener != null)
            rightLabel.addMouseListener(textFieldMouseListener);

        JPanel rightPanel = new JPanel(new BorderLayout(0, 0));
        rightPanel.setBackground(new Color(0, 0, 0, 0));
        rightPanel.add(rightLabel, BorderLayout.SOUTH);
        rightPanel.setBorder(new EmptyBorder(0, 0, 1, 0));
        rightPanel.addMouseListener(transparentEffectMouseListener);
        
        return rightPanel;
    }

    private void updateHintLabel()
    {
        if (SearchDialog.this.hintLabelPanel != null)
        {
            SearchDialog.this.upperCenterPanel.remove(SearchDialog.this.hintLabelPanel);
            SearchDialog.this.hintLabelPanel = null;
        }

        String hintText = null;
        
        if (SearchDialog.this.selectedSuggestion != null)
            hintText = SearchDialog.this.selectedSuggestion.getHintText();
            
        if (hintText != null)
        {
            SearchDialog.this.hintLabelPanel = addHintLabelToPanel(true, hintText, SearchDialog.this.searchTextFieldMouseListener);
            SearchDialog.this.upperCenterPanel.add(SearchDialog.this.hintLabelPanel);
        }
        
        SearchDialog.this.searchTextField.setMinimumSize(new Dimension(
                SearchDialog.this.searchTextField.getPreferredSize().width + 20,
                SearchDialog.this.searchTextField.getPreferredSize().height));
        
        SearchDialog.this.upperCenterPanel.updateUI();
    }
}
