package traysearch.file;

import java.io.File;
import java.io.FilenameFilter;
import java.io.IOException;
import java.net.MalformedURLException;
import java.util.Arrays;
import java.util.List;
import java.util.TreeMap;

import javax.swing.JFrame;
import javax.swing.JMenuItem;

import jcifs.smb.SmbException;
import jcifs.smb.SmbFile;
import traysearch.Autocompleter;
import traysearch.AutocompleterInterface;
import traysearch.SearchDialog;
import traysearch.Suggestion;

public class FileAutocompleter implements AutocompleterInterface
{
    static final public List<File> rootsList = Arrays.asList(File.listRoots());
    
    private String prepareInitialText(String text)
    {
        if (text.startsWith("\"")) //$NON-NLS-1$
        {
            text = text.substring(1);
            
            if (text.endsWith("\"")) //$NON-NLS-1$
                text = text.substring(0, text.length() - 1);
        }
        
        if (text.startsWith("file:///"))
            text = text.substring("file:///".length());
        
        text = text.replace('\\', '/');
                
        boolean textStartedWithDoubleSlash = text.startsWith("//");

        if (text.isEmpty() || text.equals("/") || text.equals("//"))
            return null;
        
        text = text.replaceAll("//+", "/").replace('/', '\\'); //$NON-NLS-1$ //$NON-NLS-2$
        
        if (textStartedWithDoubleSlash)
            text = "\\" + text;
        
        return text.trim();
    }

    @Override
    public String getPrefix()
    {
        return null;
    }

    @Override
    public void autocomplete(Autocompleter autocompleter, String text, JFrame parent)
    {    
        try
        {
            if (text.contains(";"))
            {
                for (String chunk : text.split(";"))
                {
                    String solvedPath = solveEnvVars(chunk);

                    this.publishSuggestion(autocompleter, solvedPath);
                    
                    if (autocompleter.wasCancelled())
                        return;
                }
            }
            else
            {
                text = prepareInitialText(text);
                
                if (text == null)
                    return;
                
                int numberOfPercents = text.replaceAll("[^%]", "").length(); //$NON-NLS-1$ //$NON-NLS-2$
                
                if ((numberOfPercents % 2) == 1)
                {
                    int indexOfPercent = text.lastIndexOf('%');
                    
                    String varPrefix = text.substring(indexOfPercent + 1);
                    
                    for (String env : System.getenv().keySet())
                    {
                        if (simplifyKeyName(env).startsWith(simplifyKeyName(varPrefix)))
                        {
                            String filePath = text.substring(0, indexOfPercent) + "%" + env + "%"; //$NON-NLS-1$ //$NON-NLS-2$
                            
                            if (new File(solveEnvVars(filePath)).exists())
                                this.publishSuggestion(autocompleter, filePath);
                        }
    
                        if (autocompleter.wasCancelled())
                            break;
                    }
                }
    
                if (numberOfPercents == 2 && text.startsWith("%") && text.endsWith("%")) //$NON-NLS-1$ //$NON-NLS-2$
                {
                    String envVarValue = solveEnvVars(text);
        
                    if (envVarValue.indexOf(';') != -1)
                    {
                        for (String file : envVarValue.split(";")) //$NON-NLS-1$
                        {
                            this.publishSuggestion(autocompleter, file);
    
                            if (autocompleter.wasCancelled())
                                return;
                        }
                    }
                    else
                    {
                        this.publishSuggestion(autocompleter, envVarValue);
                    }
                }
                else if (text.length() == 1 && FileAutocompleter.rootsList.contains(new File(text + ":\\"))) //$NON-NLS-1$
                {
                    for (File rootList : FileAutocompleter.rootsList)
                    {
                        this.publishSuggestion(autocompleter, rootList.toString().replaceAll("\\$", "")); //$NON-NLS-1$ //$NON-NLS-2$
    
                        if (autocompleter.wasCancelled())
                            return;
                    }
                }
                else if (text.matches("^[a-zA-Z]:\\\\?/?$") && rootsList.contains(new File(text.charAt(0) + ":\\"))) //$NON-NLS-1$ //$NON-NLS-2$
                {
                    if (!text.endsWith(File.separator))
                        this.publishSuggestion(autocompleter, text.charAt(0) + ":"); //$NON-NLS-1$ //$NON-NLS-2$
                    
                    if (autocompleter.wasCancelled())
                        return;
                    
                    this.completeFilePath(autocompleter, text, text.charAt(0) + ":\\", ""); //$NON-NLS-1$ //$NON-NLS-2$
                }
                else if (text.startsWith("\\\\") && (text.indexOf("\\", 2) == text.lastIndexOf("\\") || text.indexOf("\\", 2) == -1)) 
                {
                    String serverName = text.substring(2);
                    
                    String sharePrefix = "";
    
                    int indexOfShare = text.indexOf("\\", 2);
                    
                    if (indexOfShare != -1)
                    {
                        serverName = text.substring(2, indexOfShare);
                        
                        sharePrefix = text.substring(indexOfShare + 1);
                    }
                    
                    for (String share : listSmbShares(serverName))
                    {
                        if (autocompleter.wasCancelled())
                            return;
                        
                        if (share.endsWith("$"))
                            continue;
                        
                        if (share.startsWith(sharePrefix))
                            this.publishSuggestion(autocompleter, "\\\\" + serverName + "\\" + share);
                    }
                }
                else
                {
                    int lastSlash = text.lastIndexOf('\\');
                    
                    if (lastSlash == -1)
                        lastSlash = text.lastIndexOf('/');
                    
                    if (lastSlash != -1)
                    {
                        String folder = text.substring(0, lastSlash);
                        
                        if (folder.matches("^[a-zA-Z]:\\\\?/?$")) //$NON-NLS-1$
                            folder = text.charAt(0) + ":\\"; //$NON-NLS-1$
                        
                        String fileNameBeginning = text.substring(lastSlash + 1);
                        
                        this.completeFilePath(autocompleter, text, folder, fileNameBeginning);
                        
                        if (autocompleter.wasCancelled())
                            return;
                        
                        if (new File(solveEnvVars(text)).isDirectory())
                            this.completeFilePath(autocompleter, text, text, ""); //$NON-NLS-1$
                    }
                }
            }
        }
        catch(IOException e)
        {
            SearchDialog.showMessageDialog(parent, e);
        }
    }
    
    static private TreeMap<String,String[]> smbShares = new TreeMap<String,String[]>();

    static private String[] listSmbShares(String serverName) throws SmbException, MalformedURLException
    {
        synchronized(smbShares)
        {
            String[] shares = smbShares.get(serverName);

            if (shares != null)
                return shares;
        }
        
        String[] shares;
        
        try
        {
            shares = new SmbFile("smb://" + serverName + "/").list();
        }
        catch(SmbException e)
        {
            shares = new String[0];
        }

        synchronized(smbShares)
        {
            smbShares.put(serverName, shares);
        }
        
        return shares;
    }

    private void completeFilePath(Autocompleter autocompleter, String text, final String folder, String fileNameBeginning) throws IOException
    {
        if (autocompleter.wasCancelled())
            return;
        
        if (!folder.replaceAll("\\s+$", "").equals(folder)) //$NON-NLS-1$ //$NON-NLS-2$
            return;
        
        if (autocompleter.wasCancelled())
            return;
        
        final boolean contains  = fileNameBeginning.startsWith("*");  //$NON-NLS-1$
        final boolean endsWith  =  contains && fileNameBeginning.endsWith("$"); //$NON-NLS-1$
        final boolean equals    = !contains && fileNameBeginning.endsWith("$"); //$NON-NLS-1$
        
        if (contains)
            fileNameBeginning = fileNameBeginning.substring(1);
        
        if (endsWith || equals)
            fileNameBeginning = fileNameBeginning.substring(0, fileNameBeginning.length() - 1);

        if (autocompleter.wasCancelled())
            return;
        
        final String finalFileNameBeginning = fileNameBeginning;
        
        if (autocompleter.wasCancelled())
            return;
        
        File[] filesList = new File(solveEnvVars(folder)).listFiles(new FilenameFilter()
        {
            final public String simplifiedFileNameBeginning = simplifyKeyName(finalFileNameBeginning);
            
            public boolean accept(File file, String name)
            {
                if (this.simplifiedFileNameBeginning.isEmpty())
                    return true;
                
                if (equals)
                    return simplifyKeyName(name).equals(this.simplifiedFileNameBeginning);
                else if (endsWith)
                    return simplifyKeyName(name).endsWith(this.simplifiedFileNameBeginning);
                else if (contains)
                    return simplifyKeyName(name).contains(this.simplifiedFileNameBeginning);
                else
                    return simplifyKeyName(name).startsWith(this.simplifiedFileNameBeginning);
            }
        });

        if (autocompleter.wasCancelled())
            return;
        
        if (filesList != null)
        {
            for (File file : filesList)
            {
                String filePath = folder + (folder.toString().endsWith(File.separator) ? "" : File.separator) //$NON-NLS-1$ 
                        + file.getName();
                
                this.publishSuggestion(autocompleter, filePath);

                if (autocompleter.wasCancelled())
                    return;
            }
        }
    }

    public static String solveEnvVars(String text)
    {
        int firstIndexOfPercent = 0;
        
        while ((firstIndexOfPercent = text.indexOf('%', firstIndexOfPercent)) != -1)
        {
            int secondIndexOfPercent = text.indexOf('%', firstIndexOfPercent + 1);
            
            if (secondIndexOfPercent == -1)
                break;

            String envVar = text.substring(firstIndexOfPercent + 1, secondIndexOfPercent);
            
            String envValue = System.getenv(envVar);

            if (envValue != null)
                text = text.substring(0, firstIndexOfPercent) + envValue + text.substring(secondIndexOfPercent + 1);
            else
                firstIndexOfPercent = secondIndexOfPercent + 1;
        }
        
        return text;
    }

    public static File getFileFromText(String text)
    {
        if (text.matches("^[a-zA-Z]:$"))
            text += File.separator;
        
        File f = new File(solveEnvVars(text));
        
        try
        {
            f = f.getCanonicalFile();
        }
        catch(IOException e) {}
        
        if (f.isDirectory() && !f.toString().endsWith(File.separator))
            f = new File(f.toString() + File.separator);
        
        return f;
    }

    public void publishSuggestion(Autocompleter autocompleter, String ... suggestions)
    {
        if (autocompleter.wasCancelled())
            return;
        
        for (String suggestion : suggestions)
        {
            boolean doNotVerifyCurrentSuggestion = false;
            
            File file = FileAutocompleter.getFileFromText(suggestion);
            
            String canonicalFilePath = file.toString();
            
            for (int i = 0; i < canonicalFilePath.length() && i < suggestion.length(); i ++)
            {
                if (Character.toLowerCase(canonicalFilePath.charAt(i)) != Character.toLowerCase(suggestion.charAt(i)))
                    break;
                else if (canonicalFilePath.charAt(i) != suggestion.charAt(i))
                    suggestion = suggestion.substring(0, i) + canonicalFilePath.charAt(i) + suggestion.substring(i + 1); 
            }

            if ((FileAutocompleter.rootsList.contains(file) || file.isDirectory()) && suggestion.contains(File.separator))
                doNotVerifyCurrentSuggestion = true;
            
            if (!suggestion.endsWith(File.separator))
                suggestion += file.isDirectory() ? File.separator : ""; //$NON-NLS-1$
            
            FileSuggestion fileSuggestion = new FileSuggestion(suggestion, file, true);
            
            if (doNotVerifyCurrentSuggestion || !autocompleter.isCurrentSuggestion(fileSuggestion))
                autocompleter.publishSuggestions(fileSuggestion);

            if (autocompleter.wasCancelled())
                break;
        }
    }

    @Override
    public Suggestion validate(String text, JFrame parent)
    {
        text = prepareInitialText(text);
        
        if (text == null)
            return null;
        
        text = text.replaceAll("\\s+$", ""); //$NON-NLS-1$ //$NON-NLS-2$
        
        File file = FileAutocompleter.getFileFromText(text);
        
        if (file.exists())
            return new FileSuggestion(file.toString(), file, true);
        
        return null;
    }


    public static String simplifyKeyName(String key)
    {
        return key.toLowerCase()
                .replaceAll("[áàâ]", "a")
                .replaceAll("[éèê]", "e")
                .replaceAll("[íìî]", "i")
                .replaceAll("[óòô]", "o")
                .replaceAll("[úùû]", "u")
                .replaceAll("/+$", "")
                .replaceAll("\\+$", "");
    }

    @Override
    public JMenuItem getSystemTrayMenuItem()
    {
        return null;
    }

    public static boolean isPathStart(String text)
    {
        if (text.charAt(0) == '%')
            return true;
        
        if (FileAutocompleter.rootsList.contains(new File(text.charAt(0) + ":\\")) && text.charAt(1) == ':')
            return true;
        
        return false;
    }
}
